Ready for review
Select text to add comments on the plan
学习计时器 + 网站屏蔽 桌面应用（study_timer）
Context
用户在学习 Rust，需要一个"学习监督"工具：学习时打开计时；期间屏蔽 bilibili、小红书等娱乐网站；检测到长时间不操作电脑（去玩手机了）时发出警告，继续闲置则冻结计时并强制暂停，回来手动点"恢复"才能继续。

已确认的三个决策：

形态：Rust 桌面小程序（egui/eframe，置顶小窗口）
屏蔽方式：改 /etc/hosts 硬屏蔽（osascript 管理员提权弹密码框）
闲置处理：警告 → 30s 宽限 → 冻结，需手动恢复
已验证技术点：

闲置检测 CGEventSourceSecondsSinceLastEventType（CoreGraphics FFI，无需辅助功能权限）
eframe 最新 0.35.0（需 Rust ≥1.92，本机 1.96 OK），默认后端是 wgpu（很重），改用 glow 后端
notify-rust 4.18 macOS 支持；cargo run 下需先 notify_rust::set_application("com.studytimer.app")，失败则回退 osascript -e 'display notification ...'
响铃 osascript -e 'beep'
工程决策：独立 crate
在仓库根目录新建独立包 /Users/bdzhang/rust学习/rust_project/study_timer/，自带 Cargo.toml 和 .gitignore（父 .gitignore 只忽略父的 /target）。父 Cargo.toml 无 [workspace]，子 crate 完全独立，互不影响。用法 cd study_timer && cargo run。

Cargo.toml
[package]
name = "study_timer"
version = "0.1.0"
edition = "2024"

[dependencies]
eframe = { version = "0.35", default-features = false, features = ["glow", "default_fonts", "persistence", "winit/default"] }
notify-rust = "4.18"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
toml = "0.8"
chrono = "0.4"
不用默认 features（避开 wgpu）；glow 后端轻得多；不用单独加 egui（用 eframe::egui::）。
不额外加 libc/dirs/uuid：FFI 用裸 extern "C"，家目录用 $HOME，会话 id 用纳秒时间戳。
文件结构
study_timer/
├── Cargo.toml
├── .gitignore            # /target
└── src/
    ├── main.rs           # 参数(--unblock/--dry-run)、config 加载、leftover 检查、eframe 启动
    ├── config.rs         # Config + 默认值 + 加载（缺失文件→默认值，首启写默认文件）
    ├── idle.rs           # CoreGraphics FFI + IdleProbe trait
    ├── hosts.rs          # 屏蔽脚本构建、提权/免提权执行、--dry-run、leftover 检测、Blocker 后台线程
    ├── state.rs          # StudyTimer 状态机 + Effects（纯逻辑，不依赖 eframe，可单测）
    ├── logger.rs         # SessionRecord + JSONL 追加
    └── gui.rs            # TimerApp: eframe::App，状态驱动 UI，1Hz tick
设计原则：state/hosts/config/logger 完全不碰 eframe；只有 gui/main 接触 GUI 和线程。

状态机（state.rs）
Idle ─开始学习→ Running ─暂停→ Paused ─继续→ Running
Running ─闲置≥阈值→ Warning ─有操作(idle<5s)或点"立即继续"→ Running
Warning ─宽限超时→ Frozen ─点"继续学习"→ Running
任何状态 ─结束→ Idle
计时用单调模拟时间（Duration，从启动计时），逻辑无 Instant，可注入合成时间单测。
有效学习时长只累计 Running 态（Warning/Paused/Frozen 不计时冻结）。
"恢复重置闲置基线"免费实现：idle 每次从 CoreGraphics 现取，任何输入本身就是新事件，idle 归零重新爬升。
tick() 产出 Effect：RequestBlock / RequestUnblock / NotifyWarning{grace_left} / NotifyFrozen。
end() 返回 SessionResult（effective/wall 秒数、frozen_events）→ 写日志 → RequestUnblock。
屏蔽跟随会话而非状态：开始学习时生效，结束/退出时解除，Paused 期间仍生效。
线程模型（gui.rs）
除 hosts 屏蔽外全部跑在 eframe 主线程：update() 末尾 ctx.request_repaint_after(1s) 做 1Hz tick；idle 轮询是单次微秒级 FFI，内联调用。
hosts 屏蔽单独后台线程：osascript 提权会阻塞在模态密码框，不能占 UI 线程。用 Blocker { tx } + mpsc FIFO 命令通道（Block{domains, generation} / Unblock / CheckLeftover），事件回传 Blocked/Unblocked/Leftover。generation 计数防陈旧 Block。
通知/响铃是转移时刻的一次性操作，内联调用。
闲置检测（idle.rs）
const kCGEventSourceStateCombinedSessionState: u32 = 0;
const kCGAnyInputEventType: u32 = 0xFFFF_FFFF;
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventSourceCreate(state_id: u32) -> *mut c_void;
    fn CGEventSourceSecondsSinceLastEventType(source: *mut c_void, event_type: u32) -> f64;
}
OnceLock 创建一次 CGEventSourceCreate(0) 并泄漏（进程单例）。
返回负值/非有限 → None，调用方视为 0.0（视为活跃），启动时绝不误报。
trait IdleProbe { fn idle_seconds(&self) -> f64; }；state 接收裸 f64，单测直接喂合成值绕过 trait。
网站屏蔽（hosts.rs）
屏蔽/解除都通过写临时脚本文件 + do shell script "/bin/sh <tmp>" with administrator privileges（避免转义地狱；$TMPDIR 无空格）。
标记区方案（幂等、外科手术式删除）：
# study_timer begin
0.0.0.0 bilibili.com
0.0.0.0 www.bilibili.com
...
# study_timer end
awk 先剥离旧标记区 → 写临时文件 → mv 原子替换 → 追加新标记区 → dscacheutil -flushcache; killall -HUP mDNSResponder。
首次 block 备份 /etc/hosts → /etc/hosts.study_timer.bak。
崩溃恢复三层：① 优雅退出时 detached 派发 unblock（spawn 后 forget）；② 启动时 hosts_has_leftover_block() 检测到残留 → UI 横幅"恢复"按钮；③ CLI --unblock 安全阀（任何终端可执行）。
--dry-run：对 hosts.dryrun 文件执行同一流水线（免提权），打印结果供预览/测试。
纯函数分离（render_block_append/strip_marker_region/apply_block_to/apply_unblock_to）便于单测。
GUI（gui.rs）
置顶小窗 ViewportBuilder::with_always_on_top().with_inner_size([380,240])。从上到下：

大号 HH:MM:SS（有效时长，monospace 46px）+ 灰色"总时长"。
状态标签 + 按状态显示按钮：
Idle：未开始学习 · [开始学习] [退出]
Running：专注中·网站已屏蔽 · [暂停] [结束]
Paused：已暂停（屏蔽仍生效）· [继续学习] [结束]
Warning：检测到离开！{n}s 后冻结（含宽限进度条）· [立即继续] [结束]
Frozen：已冻结，回到电脑前点击继续 · [继续学习] [结束]
屏蔽状态行：屏蔽已生效（N 域名）/ 正在请求权限… / ⚠屏蔽失败（未授权）[重试]。
leftover 横幅：检测到上次未清理的屏蔽 [恢复]。
底部灰色：配置摘要 + 日志路径。
配置（config.rs）
~/Library/Application Support/study_timer/config.toml，首启写默认文件，加载失败用默认值：

idle_threshold_seconds = 180
grace_seconds = 30
sound = true
notify = true
blocked_domains = ["bilibili.com","www.bilibili.com","xiaohongshu.com","www.xiaohongshu.com","douyin.com","weibo.com"]
所有字段 #[serde(default=...)]，手改缺键也能加载。

会话日志（logger.rs）
~/Library/Logs/study_timer/sessions.jsonl，append(true) 每行一条 JSON： {"session_id","start","end","effective_seconds","wall_seconds","frozen_events","ended_by","domains"}，时间用 chrono Local。

验证
cargo build（首次编译 glow 版 eframe 约 1-2 分钟，之后增量）。先建好 Cargo.toml 立即 build，让编译在写代码期间后台完成。
单测（cargo test）：状态机全转移 + 计时/冻结账目；hosts 幂等（block 两次字节一致）、标记区恢复精确、leftover 检测；config 解析。
cargo run -- --dry-run 检查 hosts.dryrun。
手动端到端：cargo run → 开始学习 → 输密码 → curl bilibili.com 失败、nslookup 返回 0.0.0.0 → 3 分钟不动 → 警告+响铃+计时冻结 → 30s 后 Frozen → 点"继续学习"恢复（有效时间不含闲置段）→ 结束 → hosts 恢复、日志写入。
崩溃恢复：kill -9 后重启 → 横幅出现 → 点"恢复"；或 --unblock。
配置测试：改 idle_threshold_seconds=20, grace_seconds=10 验证快速触发。
风险与对策
eframe 首次编译慢 → 用 glow 后端，提前 build。
cargo run 下通知可能不显示 → set_application() + osascript 回退。
浏览器 DNS-over-HTTPS 绕过 hosts → 文档注明需在浏览器关闭"安全 DNS"，属于已知限制。
强杀后屏蔽残留 → 三层恢复（Drop 派发 unblock / 启动横幅 / --unblock）。
用户取消密码框 → 会话继续，UI 显示屏蔽失败 + 重试按钮（非致命）。
多实例争抢 hosts → 加锁文件 create_new(true)，第二个实例提示并退出。
实施顺序
cargo new --bin study_timer + Cargo.toml → 先 cargo build（吸收 eframe 编译）。
config.rs + logger.rs（纯逻辑）。
idle.rs（FFI）+ 冒烟测试。
state.rs + 全部转移/账目测试。
hosts.rs + 纯函数测试 + --dry-run + --unblock。
gui.rs + main.rs 接线（唯一碰 eframe 的部分）。
手动端到端验证。