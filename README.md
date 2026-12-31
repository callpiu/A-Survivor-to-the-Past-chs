# 海拉鲁幸存者

[A Survivor to the Past](https://github.com/BigFatDeuce/A-Survivor-to-the-Past) 的非官方简体中文版本。基于 1.6.1 Lanmola，提交 `c3fc3d2d1cf6dd4bf6c0cd71e268122d2d401111`。中文标题为本次汉化所拟。

## 下载简体中文版

| 平台 | 下载 | 运行方法 |
| --- | --- | --- |
| Windows x64 | [免安装 ZIP](https://github.com/callpiu/A-Survivor-to-the-Past-chs/releases/download/v1.6.1-zh.1/ASTP-1.6.1-zh-CN-Windows-x64.zip) | 完整解压，运行 `海拉鲁幸存者.exe` |
| Android 8.0 及以上 | [安装包 APK](https://github.com/callpiu/A-Survivor-to-the-Past-chs/releases/download/v1.6.1-zh.1/ASTP-1.6.1-zh-CN-Android.apk) | 支持 ARM64 和 x86_64，直接安装 |

安卓版使用独立包名 `com.asurvivortothepast.game.zh`，可与原版共存，使用单独的本地存档。两版默认简体中文。请从 [Releases](https://github.com/callpiu/A-Survivor-to-the-Past-chs/releases) 下载成品。GitHub 的 Code → Download ZIP 提供的是源码。

## 开始游戏

无需加载 ROM。初次进入时用英文字母或数字起名，回车确认，再选头像。若已有外语设置，可在 Options → Language 切换到简体中文。角色搜索支持原英文名。

- 用 WASD、方向键或左摇杆移动。默认自动攻击，捡起绿卢比升级。
- 按空格冲刺，Tab 切换自动与手动攻击，手动时按 J 或鼠标左键攻击。
- 武器和对应道具都升满后，开启宝箱或升级即可融合。击败最终首领后，走进发光的出口才算通关。
- 前三关通关后，点击标题画面左上角的 DLC 图标可进入《缩小帽》扩展篇。
- 这是独立同人游戏，无法读取原版 SFC 存档。保留上游的云存档、联机和排行榜功能。永久代码可恢复进度，请勿分享给他人。若只想使用本地存档，请先阅读游戏内存档页关于关闭同步的说明。
- 新建设置默认关闭原项目自动更新，以免上游程序覆盖汉化。已有设置不强制改动。切换回英文无需卸载，在“设置”里切换“语言”即可。

## 译名依据

译名参考九尾猫与睡神林克的《众神的三角力量》简体中文版。下列编号按 ROM 文本指针表从 0 计数。原版未出现的扩展篇、联动角色、首领和新装备，结合英文和日文表意译或音译。社区作者网名、版本代号、制作人员署名、联网代码和部分原图中的文字保留原样。

| 来源 | 对照 |
|---|---|
| 对白 20、27、29 | 大师之剑、海拉鲁、塞尔达、阿加尼姆 |
| 路牌 63 至 68 | 海利亚湖、卡卡利科村、东之神殿 |
| 道具 79 至 86 | 提灯、回旋镖、弓、魔法斗篷、魔法粉、佐拉脚蹼、力量手套 |
| 道具 87 至 102 | 勇气吊坠、力量吊坠、智慧吊坠、穆德拉之书、月之珍珠、冰之杖、火之杖、魔法锤、陶笛、索马利亚之杖 |
| 道具 103 至 122 | 钩索、大钥匙、强力手套、魔法镜、捕虫网、镜之盾、拜拉之杖、飞马靴 |
| 对白 309 至 314 | 加农、死亡山、三角力量、黑暗世界 |

原版的 Lamp 和 Flute 分别译为“提灯”“陶笛”。改版另设范围攻击武器 Lantern 和 Fairy Ocarina，译为“火焰灯”“妖精之笛”，便于区分。

## 维护和构建

主表在 `data/lang/zh.ron`，点唱机曲名在 `data/lang/zh.tracks.ron`。主表保留英文原表的 2,561 个键，包括 331 个原本为空的说明。引擎会根据角色属性拼接介绍。标题和中文换行逻辑随 Rust 源码提供。中文位图通过 `zh.glyphs` 和 `zh.png` 在加载时附加到图集，未改动原图集。

在已应用汉化源码的项目根目录，用支持该项目的稳定版 Rust 执行以下 PowerShell 命令。已经附带生成好的字形，正常构建无需 Python。

```powershell
$env:CARGO_PROFILE_RELEASE_LTO="false"
$env:CARGO_PROFILE_RELEASE_OPT_LEVEL="2"
cargo build --locked --release -p game
Copy-Item target/release/a_survivor_to_the_past.exe '海拉鲁幸存者.exe'
$env:ASTP_UI_LANG="zh"
& './海拉鲁幸存者.exe' --headless --uicheck
```

Windows 界面检查会在根目录生成 `uicheck-report.txt`。修改译文后，可使用 Pillow 11.3.0 和 fontTools 4.59.0，执行 `python zh/font.py 路径/fusion-pixel-12px-monospaced-zh_hans.ttf` 校验并重建字库。字体来自 [缝合像素字体 2026.11.10](https://github.com/TakWolf/fusion-pixel-font/releases/tag/2026.11.10)，许可见 `zh/OFL.txt` 与 `zh/LICENSES`。游戏代码许可见 LICENSE。

安卓版沿用上游的构建工具，依赖和签名方式见 [make_apk.py](research/tools/make_apk.py)。请在仓库外保管签名密钥和密码文件。

## 项目信息

[上游英文说明](README.en.md) · [原作仓库](https://github.com/BigFatDeuce/A-Survivor-to-the-Past) · [制作人员与素材来源](CREDITS.md) · [代码许可](LICENSE)

本项目为非官方同人游戏的社区翻译，与任天堂无关。代码采用 GPL-3.0，游戏素材、字体及商标的权利归各自权利人所有。
