<p align="center"><img src="./crates/app/icons/128x128@2x.png" alt="Handpic" width="128"></p>

<p align="center"><a href="./README.md">English</a> | 日本語</p>

# Handpic

撮った RAW をすばやく見ていき、残すものと捨てるものを決めるためのセレクトアプリです。

- Sony ARW、Canon CR3、Nikon NEF、Fujifilm RAF、OM System / Olympus ORF、DNG を読みます。JPEG だけが入ったフォルダーは閲覧専用で開きます。
- AF 点に最も近い顔を、なければ最も大きい顔を判定します。目が開いているか、カメラを向いているか、ファイルにフルサイズの JPEG があれば目がシャープかを見て、残す候補とはっきりした失敗をマークでひと目で示し、連写のコマはまとめて表示します。顔と目の検出はローカルで動き、ネットワークにはアクセスしません。
- スター、採用 / 不採用、カラーラベルは、Lightroom、Lightroom Classic、DxO PhotoLab が読めるサイドカーファイルに書き込みます。RAW ファイル自体には一切書き込みません。
- RAW に埋め込まれた JPEG プレビューだけを読むので、数千枚のフォルダーでも、写真を切り替えるたびに待たされることがありません。
- 現像も編集もしません。やることは「選ぶ」ことだけです。

対応形式は[対応状況](#対応状況)を、確認済みのカメラは [docs/humans/cameras.ja.md](./docs/humans/cameras.ja.md) を参照してください。

## はじめに

### インストール

ターミナルで 1 行を実行してください。最新リリースを Handpic が自分でアップデートできる場所にインストールし、最初の起動で許可する手順もありません。

- **macOS**（Apple Silicon または Intel。`/Applications/Handpic.app` をインストールします）と **Linux**（x86_64。`~/.local/bin/handpic` をインストールします。Python 3 が必要です）:

  ```sh
  curl -fsSL https://raw.githubusercontent.com/minodisk/handpic/main/install.sh | sh
  ```

- **Windows**（PowerShell で。`%LOCALAPPDATA%\Programs\Handpic` にインストールします）:

  ```powershell
  irm https://raw.githubusercontent.com/minodisk/handpic/main/install.ps1 | iex
  ```

または、[Releases ページ](https://github.com/minodisk/handpic/releases)の最新リリース（2.0.0 以降）から、OS に合ったファイルをダウンロードしてください。

| OS                         | ファイル                                                                                    |
| -------------------------- | ------------------------------------------------------------------------------------------- |
| macOS（Apple Silicon）     | `Handpic-<version>-macos-arm64.dmg`                                                         |
| macOS（Intel）             | `Handpic-<version>-macos-x86_64.dmg`                                                        |
| Windows                    | `Handpic-<version>-windows-x64-setup.exe`（またはポータブル版の `…-windows-x64.zip`）       |
| Linux                      | `Handpic-<version>-linux-x64.tar.gz` と `install.sh`（または `handpic_<version>_amd64.deb`） |

Handpic は Apple や Microsoft の署名を受けていないので、ダウンロードしたファイルでは最初の起動で一度だけ許可が必要です。

- **macOS**: macOS 15 以降では、最初の起動がブロックされた後に、システム設定 → プライバシーとセキュリティ →「このまま開く」を選びます。macOS 14 以前では、`Handpic.app` を右クリック →「開く」を選びます。または、`xattr -d com.apple.quarantine /Applications/Handpic.app` を一度実行します。
- **Windows**: SmartScreen の警告で「詳細情報」→「実行」を選びます。

どちらの方法でも、その後は Handpic が自分でアップデートします。ファイルごとのインストール方法とアップデートの仕組みは [docs/humans/usage.ja.md](./docs/humans/usage.ja.md#インストール) にあります。ソースからビルドする場合は [CONTRIBUTING.md](./CONTRIBUTING.md)（英語）を参照してください。

**以前のアプリを使っていた場合**（1.10.0 まで。当時の名前は Riffle）: 以前のアプリはこのアプリへアップデートされません。上の手順で Handpic をインストールしてください。判定はサイドカーにあり、設定はデフォルトから始まります。新しいインストールが引き継ぐものは [docs/humans/usage.ja.md](./docs/humans/usage.ja.md#以前のアプリから) を参照してください。

### 最初の一歩

1. 設定（`Cmd+,` / `Ctrl+,`、またはタイトルバーの右端の歯車）を開き、`Sidecar` ページで使っている現像ソフトを選びます。Lightroom（XMP、デフォルト）、DxO PhotoLab、またはその両方です。Lightroom の場合は、カラーラベルの名前を合わせるために Lightroom の表示言語も選びます。
2. フォルダーをウィンドウにドロップします（`Cmd+O` / `Ctrl+O` でも開けます）。メモリーカードから始めるときは、設定の `Import` ページでコピー先を選び、フォルダーツリーでカードを右クリックして `Import…` を選びます。コピーの実行中に最初の日付フォルダーが開きます。
3. `←` `→` で前後の写真に切り替え、`1`-`5` でスターを付け、`x` で不採用にします。
4. ピントが怪しいときは `z` で等倍表示にして、フォーカス位置を確認します。

判定はその場でサイドカーに保存されるので、保存操作はいりません。終わったら Lightroom など XMP サイドカーを読むソフトや DxO PhotoLab がそのまま取り込みます。

### ワークフローの例

1. カメラの RAW フォルダーを開いてカリングします。残す写真にスターを付け、それ以外は `x` で不採用にします（[主な機能](#主な機能)）。
2. Lightroom や DxO PhotoLab でフォルダーを開くと、判定がサイドカーから取り込まれます（[他のソフトとの連携](#他のソフトとの連携)）。残した写真を現像して JPEG で書き出します。
3. フォルダーツリーで書き出し先のフォルダーを右クリックして `Sequence JPEG Timestamps…` を選び、`<フォルダー>-sequenced/` を作ります（[主な機能](#主な機能)）。
4. `<フォルダー>-sequenced/` を Handpic で開きます。閲覧専用で開くので、並び順を確かめられます（[主な機能](#主な機能)）。
5. `<フォルダー>-sequenced/` を Google フォトにアップロードします。

## 主な機能

- **フォルダーツリー**: 左ペインでホームとマウント中のボリュームをたどり、フォルダーをクリックすると開きます。キーボードでも移動できます。フォルダーを右クリックすると、表示、撮影を見分けるためのカラーラベルの設定、名前の変更、写真の撮影日の名前への変更、サイドカーの書き直しや削除ができます（[詳しくはこちら](./docs/humans/usage.ja.md#機能)）。
- **カードからのインポート**: フォルダーツリーでメモリーカードを右クリックして `Import…` を選ぶと、写真を撮影日ごとのフォルダーに分けてコピーします。カードの中身は変更せず、何も上書きしません。最初の日付フォルダーが開くので、コピーの間にカリングを始められます（[詳しくはこちら](./docs/humans/usage.ja.md#機能)）。
- **フィルムストリップ**: 下端にサムネイルが並びます。複数を選ぶと、判定はそのすべてに適用されます。不採用のファイルをサイドカーと一緒にゴミ箱に移し、取り消し 1 回で戻せます。ペインを隠したり大きさを変えたりしてビューアを広げられます（[詳しくはこちら](./docs/humans/usage.ja.md#機能)）。
- **等倍ピントチェック**: `z` でフォーカス位置を中心に等倍表示します。別の写真に切り替えてもズームは保たれます。
- **フォーカスピーキング**: `e` で、プレビューと等倍表示の上に画像の強いエッジを赤く重ね、ピントの合った面がひと目でわかります。
- **フォーカスマスク**: `m` で、プレビューと等倍表示の上に画像のシャープな領域を緑の半透明で塗り、ピントの合った範囲を面として読み取れます。
- **フォーカスマーク**: `f` で AF 点を表示します。マークは残す候補（目がシャープで、開いていて、カメラを向いている）なら明るい緑、フルサイズで目がはっきり甘ければグレー、それ以外（その間の顔、顔がない、RAF や ORF のようにフルサイズの JPEG がないファイル、まだ計算していない）は白です。ストリップの顔のアイコンと目を閉じたアイコン、フィルターもこれに従います。顔と目の検出はローカルで動き、ネットワークにはアクセスしません（[判定の基準](./docs/humans/usage.ja.md#機能)）。
- **連写**: 1 秒以内に撮られたコマはストリップ上で帯とバッジでまとめられます。キーで連写間を移動し、連写内のコマを順に送り、連写の残りを不採用にできます（[詳しくはこちら](./docs/humans/usage.ja.md#機能)）。
- **JPEG の撮影時刻の連番化**: 書き出した JPEG のフォルダーを右クリックして `Sequence JPEG Timestamps…` を選ぶと、連写の撮影時刻を 1 秒ずつずらしたコピーを `<フォルダー>-sequenced/` に作るので、Google フォトでもコマが撮影順に並びます（[詳しくはこちら](./docs/humans/usage.ja.md#機能)）。
- **JPEG だけのフォルダー**: `<フォルダー>-sequenced/` の書き出し結果のように JPEG だけが入ったフォルダーは、撮影時刻順の閲覧専用で開くので、並び順を Handpic の中で確かめられます（[詳しくはこちら](./docs/humans/usage.ja.md#機能)）。
- **外観**: 設定の `Appearance` ページで、システムのライト / ダークに従うか、どちらかに固定するかを選び、それぞれのテーマを選べます。ウィンドウは前の位置に、最後に開いていたフォルダーとペインの状態のまま開きます。
- **MCP コンパニオン**: AI アシスタントなどの MCP クライアントが、カリングに付き添い、キーと同じ経路で判定を付けられます。デフォルトはオフで、このコンピューター内からしか接続できません。ゴミ箱への移動やフォルダーの操作は、許可しない限りあなたの確認を待ちます（[詳しくはこちら](./docs/humans/usage.ja.md#mcp-コンパニオン)）。

すべての機能と、キーの一覧は [docs/humans/usage.ja.md](./docs/humans/usage.ja.md) で説明しています（[キー](./docs/humans/usage.ja.md#キー)）。

## 他のソフトとの連携

判定は RAW の隣のサイドカーファイルに保存されます。形式は設定の `Sidecar` ページで選びます（選ぶまでは Lightroom (XMP) です）。

- **Lightroom (XMP)**: `FOO.ARW` に対して `FOO.xmp` を作ります。Lightroom などが読む形式です。採用 / 不採用は `xmpDM:good` に、カラーラベルは Lightroom と同じく `photoshop:LabelColor` と `xmp:Label` の両方に書き込みます。`xmp:Label` に書く名前は色ごとに設定で変えられます。
- **PhotoLab (.dop)**: `FOO.ARW` に対して `FOO.ARW.dop` を作ります。採用 / 不採用もここに入ります。
- **Both**: 判定を `FOO.xmp` と `FOO.ARW.dop` の両方に書き込みます。一度のカリングで Lightroom と PhotoLab の両方で現像できます。フォルダーを開いたときは 2 つのうち最後に更新された方を読むので、どちらのソフトで後から編集しても反映されます。Both に切り替えても既存のファイルは書き換えないので、判定し直すまでは 1 枚の 2 つのサイドカーの内容が食い違うことがあります。

他のソフトが作ったサイドカーはその場で編集します。スター、フラグ、ラベル以外（現像設定、キーワードなど）には手を触れません。

同じフォルダーにある、名前が同じで拡張子だけが違う 2 つの RAW（`FOO.ARW` と `FOO.DNG`）は `FOO.xmp` を共有するため、サポートしていません。2 つは 1 つの判定を共有します。一方をゴミ箱に移すときも完全に削除するときも、共有の `FOO.xmp` はもう一方のために残し、その移動を取り消すと戻るのは RAW とその `FOO.ARW.dop` だけです。`FOO.xmp` は、共有するすべての RAW が同じ操作で移るときだけ一緒に移ります。RAW ごとに `FOO.ARW.dop` を作る PhotoLab (.dop) 形式だけを最初から使い、フォルダーに `FOO.xmp` を置かないか（**Both** では共有の `FOO.xmp` も書き込みます。また、選んだ形式にかかわらず、既存の `FOO.xmp` はそうした RAW の最後の 1 つと一緒にゴミ箱に移ります）、そうした RAW を別々のフォルダーに分けてください。

### Lightroom

- Lightroom（Classic ではないもの）は、写真を読み込むときに Handpic が書いた XMP を読みます。
- Lightroom で変更したスター、フラグ、カラーラベルは、Lightroom 自身が RAW の隣の `.xmp` に書き戻します。Lightroom Classic と違い、`Ctrl+S` や自動書き出しの設定はいりません。Handpic はフォルダーを開いたときにその変更を読み込みます。
- Windows 版の Lightroom 9.5.1 で確認しています。

### Lightroom Classic

- Lightroom Classic は、写真を最初に読み込むときに Handpic が書いた XMP を読みます。
- 読み込み後は、Handpic が変更したサイドカーを再読み込みしません（再起動しても同じです）。選択中の写真だけなら、ライブラリのグリッドで写真を右クリックして `Metadata > Read Metadata from File` を選びます。フォルダー全体なら、フォルダーを右クリックして `Synchronize Folder...` を選び、`Scan for metadata updates` にチェックを入れて `Synchronize` をクリックしてください。
- Lightroom Classic はデフォルトでは XMP を書き出しません。`Ctrl+S`（`Metadata > Save Metadata to File`）で選択中の写真に書き出すか、`Catalog Settings > Metadata > Automatically write changes into XMP` をオンにしてください。
- カラーラベルは Lightroom Classic のカラーラベルセット（`Metadata > Color Label Set > Edit...`）と名前で照合されます。セットのラベル名を `Red`、`Yellow`、`Green`、`Blue`、`Purple` に変えるか、Handpic の設定でラベル名をセットの名前に合わせてください。Lightroom の各言語版のデフォルトセット用のプリセットを用意しています（Lightroom Classic が提供するすべての UI 言語）。言語の追加は [JSON ファイル 1 つ](./crates/core/i18n/README.md)で済みます。

### DxO PhotoLab

- PhotoLab は `.dop` の中の識別子で画像を見分けます。PhotoLab が一度見た画像（`.dop` が書かれていなくても、フォルダーを開くだけで該当します）に、PhotoLab の知らない識別子の `.dop` を新しく作ると、Handpic の判定を持った仮想コピーとして取り込まれ、マスターは元の状態のままになります。
- そこで Handpic は `.dop` を新しく作るときに PhotoLab のデータベース（Windows では最も新しい `%APPDATA%\DxO\DxO PhotoLab N\Database\PhotoLab.db`、macOS では最も新しい `~/Library/DxO PhotoLab vN/DOPDatabaseVN.dopdata`）から画像の識別子を読んで書き込みます。PhotoLab は判定をマスターに反映します。macOS では `/Volumes` 以下のフォルダーはまだ検索せず、ランダムな識別子のままになります。
- データベースが見つからないとき（PhotoLab が入っていないとき）も、新しい `.dop` はそのまま使えます。PhotoLab はマスターとして取り込みますが、すでにその画像を見ていた場合は判定が仮想コピーに入ります。
- すでにある `.dop` は、これまでどおりその場で編集します。
- Windows 版の PhotoLab 10.0.1 で確認しています。

### MCP コンパニオン

Handpic は [MCP](https://modelcontextprotocol.io/) のエンドポイントを提供でき、MCP クライアント（AI アシスタントなど）をカリングの相棒にできます。デフォルトはオフです。設定の `MCP` ページで `Let MCP clients connect` をオンにすると、サーバーはすぐに起動し、以後の起動時にも起動します。同じページにアドレスと動作中かどうかが表示されます（[docs/humans/usage.ja.md](./docs/humans/usage.ja.md#mcp-コンパニオン)を参照）。サーバーはこのコンピューター内だけで次の URL を待ち受けます。

```text
http://127.0.0.1:41917/mcp
```

Streamable HTTP で MCP を話すクライアントなら、この URL だけで接続できます。例を 2 つ挙げます。

- **Claude Code**:
  `claude mcp add --transport http handpic http://127.0.0.1:41917/mcp`
- **Claude Desktop**: `claude_desktop_config.json` に次を追加します。`npx -y mcp-remote` を経由するので Node.js が必要です（`url` を直接書く形は検証していません）。

  ```json
  {
    "mcpServers": {
      "handpic": {
        "command": "npx",
        "args": ["-y", "mcp-remote", "http://127.0.0.1:41917/mcp"]
      }
    }
  }
  ```

各ツールの動作は [docs/humans/usage.ja.md](./docs/humans/usage.ja.md#mcp-コンパニオン) で説明しています。

## 対応状況

チェックのないものはまだ検証できていません。使ってみた結果の報告は大歓迎です。

### OS

- macOS（Apple Silicon）
  - [x] 26
- Windows
  - [x] 11
- Linux
  - [x] Ubuntu

動いた場合は Discussions の[OS 動作報告スレッド](https://github.com/minodisk/handpic/discussions/286)に投稿してください。動かない場合は[OS 用の issue テンプレート](https://github.com/minodisk/handpic/issues/new?template=os.yml)から issue を立ててください。

### RAW 形式

- ARW
- CR3
- DNG
- NEF
- ORF
- RAF

JPEG（`.jpg` / `.jpeg`）だけが入り、RAW ファイルを含まないフォルダーは閲覧専用で開きます。サムネイル、プレビュー、EXIF の行を撮影時刻順に表示し、スター、フラグ、カラーラベル、サイドカー、ピント候補の表示はありません。

実際のファイルで確認したカメラ、カメラごとに記録している情報、それによって変わる機能は [docs/humans/cameras.ja.md](./docs/humans/cameras.ja.md) にまとめています。対応状況を形式ごとではなくカメラごとに載せている理由は [docs/humans/raw-formats.ja.md](./docs/humans/raw-formats.ja.md) で説明しています。

[docs/humans/cameras.ja.md](./docs/humans/cameras.ja.md) に載っていないカメラで動いた場合は Discussions の[カメラ動作報告スレッド](https://github.com/minodisk/handpic/discussions/287)に投稿してください。動かない場合は[カメラ用の issue テンプレート](https://github.com/minodisk/handpic/issues/new?template=camera.yml)から issue を立ててください。調査にはサンプルファイルが必要なので、添付（またはリンク）をお願いします。1 枚で十分ですが、できれば横位置と縦位置の 2 枚があると、回転とフォーカスマークも確認できます。

### サイドカー形式とソフト

- XMP
  - [x] Adobe Lightroom
  - [x] Adobe Lightroom Classic
- DOP
  - [x] DxO PhotoLab

Handpic で付けたスター、フラグ、カラーラベルがソフト上で正しく表示された場合は、Discussions の[ソフト動作報告スレッド](https://github.com/minodisk/handpic/discussions/288)に投稿してください。表示されない場合は[ソフト用の issue テンプレート](https://github.com/minodisk/handpic/issues/new?template=software.yml)から issue を立ててください。

## 開発者向け

- ソースからのビルド: [CONTRIBUTING.md](./CONTRIBUTING.md)（英語）
- パフォーマンス計測: [docs/humans/performance.ja.md](./docs/humans/performance.ja.md)

## ライセンス

Handpic は次のいずれかのライセンスで提供します。どちらを選ぶかは利用者の任意です。

- MIT ライセンス（[LICENSE-MIT](./LICENSE-MIT)）
- Apache License, Version 2.0（[LICENSE-APACHE](./LICENSE-APACHE)）

リポジトリやアプリに同梱しているサードパーティの素材は、それぞれのライセンスに従います。

- YuNet 顔検出モデル: MIT、[crates/core/models/LICENSE](./crates/core/models/LICENSE)
- MediaPipe Face Landmarker モデル（Google の TFLite から ONNX に変換）と移植した顔ジオメトリのデータ: Apache-2.0、[crates/core/models/LICENSE-mediapipe](./crates/core/models/LICENSE-mediapipe)
- Pillow から移植したリサンプリング: MIT-CMU、[crates/core/LICENSE-pillow](./crates/core/LICENSE-pillow)
- Focus Points プラグインから取り込んだ Nikon の AF 点の対応表: Apache-2.0、[crates/core/LICENSE-focuspoints](./crates/core/LICENSE-focuspoints)
- gpui-kit から取り込んだテーマ: Apache-2.0（Harper と Fahrenheit は CC BY-SA 4.0）、[crates/app/themes/LICENSE](./crates/app/themes/LICENSE)
- GPUI のクレート: Apache-2.0、[crates/app/packaging/NOTICE-gpui](./crates/app/packaging/NOTICE-gpui)
- Lucide のアイコンとそれを元にした 3 つのアイコン: ISC、[crates/app/LICENSE-lucide](./crates/app/LICENSE-lucide)
- HDR PQ の CR3 プレビューの HEVC デコーダー [hpvcd](https://github.com/awxkee/hpvcd): BSD-3-Clause OR Apache-2.0
