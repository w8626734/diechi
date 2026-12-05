# 叠池 (diechi)

Muse 多账号池管理 iOS 应用，照“叠号”做：导 cookie、每个号一个独立网页容器、直接刷 muse.ai 聊天。

## 设计

浅色、微信/QQ 风格、绿色点缀。底部三栏：消息 / 联系人 / 我的。

- **消息**：搜索框 + 筛选 chips + 会话行（头像、名字、“点击打开会话”、额度条、重置日期、渠道角标）+“额度与登录态总览看板”入口。
- **联系人**：搜索框 + 可折叠分组（Muse · Meta 有 19 个号；Hark、 Cue · Manus、小豆 · 豆包、ChatGPT · Dot、API / CLI 成员先空着）。每号一行（⚡轻聊 / ✏️编辑 / 🗑️删除、额度条、重置日期）。
- **我的**：设置、同步备份、一键导入 cookie、关于。不要监控类内容。
- **额度与登录态总览看板**：4 张统计卡（总账号/可用账号/限额异常/Cookie 临期过期）、两行筛选 chips、表格（平台/账号 | 登录态 | 额度/重置 | Cookie 有效期 | 操作）。

坚决不要的：网关页、服务器页、分钥匙管理页——服务器端的东西不要往 App 上加。

## 聊天机制

不走网关，不走 API key，不走分钥匙聊天。每个账号：导入 cookie → 独立 WebView（iOS 上每号独立 WKWebsiteDataStore）→ 直接打开 muse.ai 浏览/聊天。分钥匙、网关那套只留在服务端给 Telegram 机器人用，不进 App。

## Cookie 一键导入

App 连上用户的服务器，点一下就把 19 个号的 cookie 全拉下来，分别导进各自的 WebView，不用手动一个个粘贴。一个导入接口就行，19 个号都能导。接口由助手这边配，App 只存本机，不上传。入口在“我 → 同步/导入”或“联系人 → + 新增账号 → 从服务器一键导入”。也支持手动粘贴（JSON 数组、Netscape cookies.txt、HTTP Cookie 请求头）。

## 结构

- `dist/` — 前端（移动端优先的 Web 应用，浅色三栏 + 额度看板）。
- `src-tauri/` — Tauri 2 工程（Rust）。`open_account` 命令为每个账号开一个 muse.ai 会话窗口。

## 关键约定

- **仓库里绝不放任何密钥、分钥匙、cookie、token。**
- 绝不给池账号发测试聊天消息；验证只用只读接口。

## 本地检查

```sh
cargo check --manifest-path src-tauri/Cargo.toml
```

## iOS 构建（CI）

GitHub Actions（macOS runner）跑 `cargo tauri ios build` 出未签名 `.ipa`，产物上传为 Actions artifact。
自签安装：AltStore / SideStore / Sideloadly，免费个人 Apple ID 签名 7 天续签一次（与叠号 iOS 说明一致）。
