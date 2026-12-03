use leptos::prelude::*;

use crate::{components::title::Title, pages::home::components::project_card::ProjectCard};

/// Project information in right
#[component]
pub fn ProjectInfo() -> impl IntoView {
    view! {
        <div class="experience">
            <div class="experience-section">
                <div class="section-divider"></div>
                <div class="experience-section-title">
                    <Title>工作经历</Title>
                </div>
                <div class="section-divider"></div>
            </div>
            <div class="job">
                <div class="job-title">
                    "软通动力信息技术（集团）股份有限公司"
                </div>
                <div class="job-period">"2025.11.05 - 2027.01.01"</div>
                <div class="job-description">
                    "参与 Quick Tracking、AI CGO 和营销自动化产品的前端开发与维护，开发分析看板、数字员工与技能管理、国际短信等功能，参与客户 SSO 集成。"
                </div>
            </div>
            <div class="job">
                <div class="job-title">视尔信息科技有限公司</div>
                <div class="job-period">"2022.02 入职"</div>
                <div class="job-description">
                    "工作内容：参与公司的主要平台开发与维护，主导平台的前端开发。参与平台的后端新功能开发以及维护。负责公司内部测试服务器以及线上服务器的运维部署工作。负责公司内部 GitLab 的维护以及 CI 搭建。独立开发公司内部工具。"
                </div>
            </div>
            <div class="job">
                <div class="job-title">浙深供应链</div>
                <div class="job-period">
                    2021.04 - 2021.09
                </div>
                <div class="job-description">
                    "工作内容：参与公司主要产品的模块开发，主导 B 端供应链系统的前端开发工作。同时负责公司内部的基础桌面运维。"
                </div>
            </div>

            <div class="experience-section">
                <div class="section-divider"></div>
                <div class="experience-section-title">
                    <Title>项目经验</Title>
                </div>
                <div class="section-divider"></div>
            </div>
            <p class="project-card project-text">
                "截至 2026 年 12 月，在 Alibaba Code 的 34 个仓库有贡献记录，累计发起 179 个合并请求，其中 160 个已合并。"
            </p>
            <ProjectCard
                project_title="Quick Tracking"
                project_tag="数据产品"
                project_stack=vec!["React", "TypeScript", "Ant Design", "Java"]
                project_description="用户行为分析平台，提供埋点管理、分析看板、A/B 实验和应用性能监控。"
                project_duty="前端开发与后端集成"
                project_duties=vec![
                    "实现 SQL 参数化查询、报表保存和看板 SQL 卡片，修复周期对比中的多分组数据匹配问题",
                    "补齐埋点管理与校验事件及主应用性能上报，完善鸿蒙崩溃分类和告警配置",
                    "实现 A/B 实验报告的完整 PNG 导出，修复筛选后图表指标为空的问题",
                    "为 CDP 用户画像接入组织隔离与敏感字段导出控制，修复人群规则编辑与预览的条件回显",
                    "完成阿里云控制台统一域名路由、日语支持和国内外站 APM 订购适配，改造客户 SSO 登出并配套更新测试环境配置",
                ]
            />
            <ProjectCard
                project_title="AI CGO"
                project_tag="智能营销平台"
                project_stack=vec!["React", "TypeScript", "Ant Design"]
                project_description="面向品牌团队的智能营销工作台，支持数字员工、技能中心、多空间管理和媒体渠道接入。"
                project_duty="前端开发"
                project_duties=vec![
                    "实现数字员工创建向导与入职进度，接入档案同步、创建结果确认和批量技能添加",
                    "开发技能中心目录分页与个人技能管理，支持系统和个人技能挂载，并保护预置技能",
                    "实现多空间管理，接入数字员工权限校验与组织作用域隔离，完善媒体账号授权流程",
                ]
            />
            <ProjectCard
                project_title="营销自动化"
                project_tag="投放与触达"
                project_stack=vec!["React", "TypeScript"]
                project_description="支持人群筛选、周期投放、国际短信触达及点击分析。"
                project_duty="前端开发"
                project_duties=vec![
                    "开发可拖拽的 7×24 周投放时段选择器，支持排除午休，为排除人群加入绝对与相对时间筛选",
                    "开发国际短信总览和群发页面，接入主应用菜单权限与发送频控配置",
                    "实现多短链点击明细导出，开发单图文特效模板，完善预览、链接校验与复制回显",
                ]
            />
            <ProjectCard
                project_title="LogCloud"
                project_tag="事件管理"
                project_stack=vec!["React", "Ant Design"]
                project_description="日志事件列表与开发计划管理模块。"
                project_duty="前端维护"
                project_duties=vec![
                    "修复事件列表查询参数，按当前事件加载可选代码模板及对应内容",
                ]
            />
            <ProjectCard
                project_title="Prism Node"
                project_tag="网络代理工具"
                project_stack=vec!["Node.js", "TypeScript", "pnpm", "Vitest"]
                project_description="支持 HTTP/HTTPS 转发及 SOCKS5 上游的网络代理工具。"
                project_duty="开发与维护"
                project_duties=vec![
                    "实现 SOCKS5 上游不可用时的回退处理，完善连接异常处理",
                    "将运行时从 Bun 迁移到 Node.js，切换到 pnpm 并补充代理转发的单元测试",
                ]
            />
            <div class="project-company">
                视尔信息科技有限公司 - 项目
            </div>
            <ProjectCard
                project_title="云汇展平台"
                project_tag="三维实时渲染平台"
                project_stack=vec![
                    "React",
                    "Redux",
                    "Three.js",
                    "WASM",
                    "Ant Design",
                    "TypeScript",
                    "Axios",
                ]
                project_description="使用 Three.js 技术实现的 3D 展台平台，具有多种功能，支持 3D 模型的渲染、全景图的展示模式。同时提供编辑端与展示端，用户可以在编辑端对三维场景进行编辑，并通过平台链接一键上架分享三维展台；对接微信平台，实现微信一键登录，卡片分享等功能；对接市面大模型服务，实现智能 AI 客服，在展台内通过语音、文字等方式与大模型交互，同时支持语音操作展台等功能；通过 WebSocket 技术多人联机在线浏览展台，并配合即构服务实现在线聊天、音视频通话功能。"
                project_duty="主要开发人员"
                project_duties=vec![
                    "编辑器 UI 开发，实现与 Three.js 的交互",
                    "通过接口联动，实现后台账号素材管理，展台的控制",
                    "通过 React i18n 实现多语言切换，以及通过调用实时翻译接口实现动态内容翻译",
                    "基于 html2canvas 与 canvas API 渲染图片以及保存功能",
                    "对接微信，实现扫码关注打开展台、扫码登录、移动端微信一键登录、微信分享等功能",
                    "使用 WASM、Web worker 等技术优化三维模型加载速度",
                    "使用 MediaStream API 配合大模型服务器实现语音控制展台",
                    "使用 WebSocket 配合即构服务实现的多人在线，音视频聊天",
                    "系统日常迭代开发、维护及优化",
                ]
            />
            <ProjectCard
                project_title="Gorra"
                project_tag="实时在线后端"
                project_stack=vec!["Golang", "WebSocket", "gorilla/websocket", "net/http", "Docker"]
                project_description="通过 Golang 的 net/http 实现的 RESTful API 服务，以及 gorilla/websocket 实现的多人实时在线功能；通过对 WebSocket 消息的封装，实现在同一个展台中对不同账号实现权限控制，实现主持人以及参会人员角色；通过与即构服务的对接，实现在三维场景中的实时投屏，视频串流等功能。基于 WebSocket 实现的文字聊天服务，用于在云汇展平台的大模型聊天中；"
                project_duty="独立开发"
                project_duties=vec![
                    "net/http 实现的 RESTful API 服务",
                    "gorilla/websocket 实现的多人实时在线功能",
                    "对接平台已有数据库，实现用户账号权限控制，会议控制等功能",
                    "基于 WebSocket 实现的文字聊天服务",
                    "负责线上的部署，版本的迭代管理",
                    "系统日常迭代开发、维护及优化",
                ]
            />
            <ProjectCard
                project_title="Ant Encrypt"
                project_tag="多端加密工具"
                project_stack=vec!["Rust", "WASM", "Trunk", "CLI", "Linux", "Windows"]
                project_description="使用 Rust 实现的加密工具，通过 WASM 技术实现在云汇展等平台中的对接，实现在浏览器中实时的加解密数据；通过静态链接的方式实现 CLI 工具，对接后端在 Linux 服务器上的实时加解密功能；通过 Trunk 构建 WASM 到私有 NPM 源，实现前端工具链可以无缝接入。"
                project_duty="独立开发"
                project_duties=vec![
                    "Rust 实现对字节的加密和解密",
                    "WASM 实现对浏览器中的加解密",
                    "CLI 实现对 Linux 服务器上的加解密",
                    "Trunk 构建 WASM 到私有 NPM 源",
                ]
            />
            <ProjectCard
                project_title="Three Library"
                project_tag="三维渲染库"
                project_stack=vec!["Three.js", "WASM", "TypeScript", "Web Worker"]
                project_description="通过对 Three.js 的封装，实现对云汇展等平台的三维渲染提供驱动。"
                project_duty="开发人员"
                project_duties=vec![
                    "优化项目的构建，实现部署到私有 NPM 源",
                    "通过 WASM、Web worker 等技术优化三维模型加载速度",
                ]
            />
        </div>
    }
}
