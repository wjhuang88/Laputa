# Laputa

[English](README.md) | [简体中文](README.zh-CN.md)

Laputa 是一个面向普通用户的智能桌面视频创作产品。它希望把个人照片和视频，通过一个足够简单、没有歧义的交互闭环，转化为完整的 Vlog 成片：

> 添加素材 → 描述想要的结果 → 查看第一版 → 选中并修改 → 导出。

Laputa 使用 [Talos](https://github.com/wjhuang88/talos) 作为内嵌的 Agent Loop Runtime。产品领域模型、项目状态、媒体工具、Timeline、Provider 抽象、渲染能力和 GUI 均由 Laputa 自己负责。

## 产品目标

Laputa 不希望把传统专业剪辑软件简单“套一层 AI”，也不希望把 ComfyUI 一类工作流节点直接暴露给普通用户。

核心原则是：

> 用户表达“想要什么”，系统负责决定“怎么做”。

普通用户不需要理解模型、Provider、工作流、Track、关键帧、生成参数等技术概念。默认操作模型尽量收敛为：

- **说**：用自然语言描述创作目标或修改意图。
- **选**：选中某个场景、片段或素材，作为默认修改作用域。
- **拖**：在顺序、时长等空间关系上使用最直觉的直接操作。

## 当前状态

截至 2026-12-30，Story **A/B/C/E 已 Complete/Closed**，包括 Story A 于 2026-10-20 获得用户“符合预期”确认的真实桌面导入/重开验收；Story E 的 E1–E5b 已闭环。Story **D / Issue #5** 已合并真实 GPUI Film Workspace、Preview 与 Scene Strip/Selection 产品接线，自动化 CI 通过，但 **2026-11-16 高保真视觉验收 FAIL（MA-D-VIS-01），需按[返工方案](docs/iterations/2026-11-16-workspace-visual-rework.md)修复；MA-D-01 真实桌面交互验收仍待完成**，因此保持 Open。Story **F / Issue #7** 进行中：F1 确定性编辑核心、F2 Talos 编辑 Tool 已合并，F3a 为 Scene Strip 提供直接操作按钮与预览更新；F3b1 原生拖放排序已由 PR #36 合并（真实桌面鼠标验收 UNRUN）；F3b2 提供 0.5 秒步进的精细裁切（PR #38 已合并，真实桌面预检 UNRUN）；拖拽裁切手柄、自然语言输入、F4 生成变体及真人验收仍未完成。Story G/H 尚待实现。

所有当前需要你人工执行、未来才可执行以及可选的外部 API 真实烟测，统一记录在 **[人工验收台账](docs/acceptance/MANUAL-ACCEPTANCE.md)**。自动化 Xvfb/CI 结果不替代人工验收，也不需要重复验收已完成的 Story A。

### 桌面 GUI

桌面产品入口收敛为唯一显式声明的 `laputa-desktop` binary，并通过 `desktop-ui` feature 启用。

启动项目首页：

```sh
cargo run -p laputa-app --features desktop-ui --bin laputa-desktop
```

创建项目请从桌面启动页点击**新建项目**，当前桌面程序没有 `create` 子命令。

直接打开已有项目只需传入**一个项目目录参数**：

```sh
cargo run -p laputa-app --features desktop-ui --bin laputa-desktop -- ./demo-project
```

桌面导入使用系统多文件选择器，媒体 probe 继续复用 `ffprobe`，因此需要安装 FFmpeg。导入工作在 UI 线程之外运行；成功后 Asset Browser 会直接从最新 `ProjectManifest` 展示素材，失败则保留已有项目状态并显示可恢复错误。Laputa 只读引用导入的原始素材；项目元数据、缓存以及后续派生文件均保存在 `<project>/.laputa/` 下，不覆盖原文件。

当前 Asset Browser 先展示媒体类型、文件名以及可用的时长/尺寸元数据，不以缩略图生成扩大 Story A 范围。视觉层级遵循 [Laputa V0.1 UI/UX 基线](docs/design/UI-UX-VISION-v0.1.md)。

目前素材理解、Talos First Cut、生成式媒体基础能力、真实 Preview/Scene Strip 均已实现；Story D 的最后人工确认尚未完成。F1/F2 已支持部分 Selection 局部修改；F3a 在**选中 Scene Strip 片段后**提供前移/后移、缩短 20%、删除以及“保留这个片段”/“取消保留”按钮。成功修改会持久化影片并重新生成预览，原始素材保持不变。**F3b1 鼠标拖动排序代码已合并，真实桌面验收尚未执行；F3b2 已提供步进裁切按钮；拖拽裁切手柄及真正可提交的自然语言输入仍未完成**，生成式“换一个”属于 F4；Critic（G）和最终导出（H）仍待推进。

测试直接操作时，请打开一个至少有两个 Scene 且已有 First Cut 的项目，点击底部片段后在右侧操作。也可以将场景卡片拖到另一张卡片上以插入其前面，或拖到末尾投放区以移动到最后。选中照片后，在右栏按 −/+0.5 秒调整照片时长；选中视频后，分别调整片头、片尾源位置。显示的是实际源位置或照片时长；锁定和越界操作会被拒绝，不修改原始素材。每次有效裁切立即保存，停止连续点击 300 毫秒后开始刷新预览。原视频时长未知时不能延长片尾。真实拖放及裁切验收仍由[人工验收台账](docs/acceptance/MANUAL-ACCEPTANCE.md)记录。

### Film Workspace 视觉返工 V1（技术代码已合并）

Story D 的 PR #39 已将图片/视频缩略图接入 Film Workspace，素材区改为双列，底部场景条改为较大的横向缩略卡；PR #47 已将视频场景卡和右侧片段预览改为按裁切入点取帧，同一视频的不同片段不再复用素材首帧。缩略图由 FFmpeg 只读生成到项目缓存，原媒体不会被修改；缩略图失败时显示类型占位，并可以重新加载。六场景合成媒体与 Xvfb 截图仅用于**技术回归**，不等于真实摄影素材下的视觉验收。当前 [MA-D-VIS-01](docs/acceptance/MANUAL-ACCEPTANCE.md) 仍为 **FAIL**，待用户对真实桌面效果明确认可。

## 核心产品原则

- **面向大众**：默认流程中不要求用户理解专业剪辑和 AI 基础设施概念。
- **Agent 驱动**：Talos 根据用户创作意图，自主调用粗粒度 Vlog Tools 完成任务。
- **直接操作优先于对话的场景仍保留直接操作**：选择、拖动排序、裁切、删除、播放、锁定等动作无需强制经过 Agent。
- **Selection 即上下文**：有明确选中对象时，自然语言默认作用于 Selection；没有 Selection 时默认作用于当前成片；显式语言作用域可以覆盖 Selection。
- **Provider 按功能抽象**：稳定边界是媒体理解、视频生成、图片生成、语音识别、语音合成等能力，而不是 MiniMax、Gemini、Runway 等供应商名称。
- **Tool 可以自然编排多个 Provider**：Tool 表达 Agent 能理解的业务动作，内部可以组合多个 Provider 和确定性媒体引擎，不强制增加无意义的 Service 层。
- **非破坏性编辑**：原始素材不可修改，所有编辑和生成内容都作为独立派生 Artifact 存在。
- **外部 API 可作为 V0.1 启动方案**：第一版优先验证产品闭环，而不是先投入本地模型部署；后续可以在 Provider 边界下逐步替换为本地或开源实现。

## V0.1 用户主流程

V0.1 重点验证一条单一、直觉的主路径：

1. 用户创建项目并导入照片/视频。
2. Laputa 自动理解素材并形成可复用的结构化 Project World。
3. 用户用一句自然语言描述目标，例如：
   > “帮我做一个 60 秒左右的京都旅行 Vlog，自然温暖一点，重点突出两个人。”
4. Talos 自动选择素材、组织故事并生成 First Cut。
5. 用户直接观看 Preview，并通过 Scene Strip 理解当前视频结构。
6. 用户选中某个片段后说“这里短一点”“换一个”“人物别动太多”，系统自动把 Selection 作为默认修改范围。
7. 用户也可以直接拖动排序、裁切、删除或锁定满意片段。
8. Laputa 可对 Preview 做结构化 Critique，并在明确预算/重试边界内自动修复明显问题。
9. 用户导出最终 MP4。

## 架构边界

```text
                     Laputa Desktop App
                            │
                            ▼
                       Project World
                            │
                            ▼
                       Talos Runtime
                            │
                         Vlog Tools
                            │
              ┌─────────────┼─────────────┐
              ▼             ▼             ▼
          Providers      Local Media    Timeline
                         Engines         / Render
              │             │
              ▼             ▼
       外部 API / 本地模型   FFmpeg 等
```

### Talos 负责

- Agent Loop
- Tool Calling
- Session / Context
- Skills
- Provider-independent Agent execution
- Background job / runtime event 能力

### Laputa 负责

- Vlog / Project 领域模型
- Asset / Story / Timeline / Artifact
- Vlog Tools
- 功能型 Provider 抽象
- Provider 路由和降级
- FFmpeg / 媒体处理
- GUI
- Preview / Export

Talos 不应感知 `Shot`、`Timeline`、Vlog、FFmpeg 或具体生成模型等 Laputa 领域概念。

## Workspace 结构

- `crates/laputa-app`：桌面应用与 GPUI 产品入口。
- `crates/laputa-domain`：Project World 与领域模型。
- `crates/laputa-agent`：Talos Runtime 组合与 Laputa Tools。
- `crates/laputa-provider`：按功能定义的 Provider Contracts。
- `crates/laputa-media`：确定性媒体处理、项目持久化、非破坏性导入与后续 Artifact 管理。
- `crates/laputa-timeline`：Timeline IR 与渲染侧编辑模型。

## 需求与开发入口

- [V0.1 产品需求](docs/reference/PRODUCT-REQUIREMENTS-v0.1.md)
- [UI/UX 视觉基线](docs/design/UI-UX-VISION-v0.1.md)
- [架构基线](docs/reference/ARCHITECTURE.md)
- [产品愿景](docs/reference/PRODUCT-VISION.md)
- [LAPUTA-001 MVP Epic](docs/backlog/active/LAPUTA-001-agentic-vlog-mvp.md)
- [GitHub Issues](https://github.com/wjhuang88/Laputa/issues)
- [项目治理与文档地图](docs/README.md)
- [人工验收台账（含跨会话操作步骤）](docs/acceptance/MANUAL-ACCEPTANCE.md)
- [Agent 开发规则](AGENTS.md)

## 当前 MVP 任务链

- #1 `LAPUTA-001`：Agentic Consumer Vlog MVP
- #2 `LAPUTA-001-A`：Complete（2026-10-20 真实桌面人工验收已通过）
- #3 `LAPUTA-001-B`：Complete（外部 Gemini smoke 可选）
- #4 `LAPUTA-001-C`：Complete（真实 LLM smoke 可选）
- #5 `LAPUTA-001-D`：In Progress（**MA-D-01 真实桌面人工验收待执行**）
- #6 `LAPUTA-001-E`：Complete（E1–E5b；Runway live smoke 可选）
- #7 `LAPUTA-001-F`：Selection 作用域修改与直接操作
- #8 `LAPUTA-001-G`：Preview Critic 与有界自动修复
- #9 `LAPUTA-001-H`：工程恢复与最终 MP4 导出
