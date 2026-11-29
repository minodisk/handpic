<p align="center"><a href="./cameras.md">English</a> | 日本語</p>

# カメラが記録する情報

一部の機能は、カメラが RAW ファイルに記録している情報に左右されます。下の表は、実際のファイルで確認したすべてのカメラを載せています。RAW 形式については[対応状況](../../README.ja.md#対応状況)を、機能そのものについては [usage.ja.md](./usage.ja.md) を、同じ RAW 形式でもカメラによって違いが出る理由については [RAW ファイルはどう違うのか](./raw-formats.ja.md)を参照してください。

Handpic は RAW ファイルに埋め込まれた JPEG プレビューを見てセレクトします。埋め込み JPEG プレビューのない RAW はその目的の外にあり、サポートしていません。`no embedded preview` になるのは意図どおりの結果で、Handpic は代わりにセンサーのデータをデコードしたり、非圧縮の小さなサムネイルを描いたりはしません。発売が今年より 10 年以上前のカメラ（2026 年の時点では 2016 年より前の発売）や、最大の埋め込み JPEG の長辺が 1280 px 未満でピントを判断するには小さすぎるカメラは、積極的にはサポートしません。ここにも[対応状況](../../README.ja.md#対応状況)にも載せず、新しい対応もしません。そうしたカメラのファイルでもすでに開けるものは、Handpic が開くのを止めないので、引き続き開けます。年に一度、新しい基準で表を見直し、基準を下回ったカメラをドキュメントだけの変更で表から外します。

| カメラ | AF 点 | AF 枠のサイズ | 顔追尾 | 1 秒未満の撮影時刻 |
|---|---|---|---|---|
| Sony α1 | ✓ | ✓ | – | ✓ |
| Sony α9 III | – | – | – | ✓ |
| Sony α9 II | ✓ | – | – | ✓ |
| Sony α7 V | ✓ | ✓ | ✓ | ✓ |
| Sony α7 IV | ✓ | ✓ | ✓ | ✓ |
| Sony α7R V | ✓ | ✓ | ✓ | ✓ |
| Sony α7R IV | ✓ | – | – | – |
| Sony α7R IVA | ✓ | – | – | – |
| Sony α7S III | ✓ | ✓ | ✓ | ✓ |
| Sony α7C II | ✓ | ✓ | – | ✓ |
| Sony α7CR | ✓ | ✓ | – | ✓ |
| Sony α7C | ✓ | – | – | ✓ |
| Sony α6700 | ✓ | ✓ | ✓ | ✓ |
| Sony α6400 | ✓ | – | – | – |
| Sony α6600 | ✓ | – | – | – |
| Sony ZV-E1 | ✓ | ✓ | ✓ | ✓ |
| Sony ZV-E10 | ✓ | – | – | ✓ |
| SIGMA BF | ✓ | – | – | – |
| SIGMA fp L | – | – | – | – |
| Leica M11-P | – | – | – | – |
| Leica M11 | – | – | – | – |
| Leica M10-R | – | – | – | – |
| Leica M10 | – | – | – | – |
| Leica SL3 | – | – | – | ✓ |
| Leica SL3-S | – | – | – | ✓ |
| Leica SL2 | – | – | – | – |
| Leica Q3 43 | – | – | – | ✓ |
| Leica Q3 | – | – | – | ✓ |
| Leica Q2 | – | – | – | – |
| Leica CL | – | – | – | – |
| Pentax K-1 Mark II | – | – | – | – |
| Pentax K-1 | – | – | – | – |
| Pentax K-3 Mark III | – | – | – | ✓ |
| Pentax K-3 Mark III Monochrome | – | – | – | ✓ |
| Pentax K-70 | – | – | – | – |
| Pentax KP | – | – | – | – |
| Ricoh GR III | – | – | – | – |
| Ricoh GR IIIx | – | – | – | – |
| Apple iPhone 17 Pro Max | – | – | – | ✓ |
| Apple iPhone 16 Pro | – | – | – | ✓ |
| Apple iPhone 13 Pro Max | – | – | – | ✓ |
| Apple iPhone 13 Pro | – | – | – | ✓ |
| Apple iPhone 13 | – | – | – | ✓ |
| Apple iPhone 12 Pro | – | – | – | ✓ |
| Google Pixel 8 Pro | – | – | – | ✓ |
| Google Pixel 7 Pro | – | – | – | ✓ |
| Samsung Galaxy S23 Ultra | – | – | – | ✓ |
| Samsung Galaxy S23+ | – | – | – | ✓ |
| Samsung Galaxy S23 | – | – | – | ✓ |
| Samsung Galaxy S22 Ultra | – | – | – | ✓ |
| Samsung Galaxy S22 | – | – | – | ✓ |
| Samsung Galaxy S21 Ultra | – | – | – | ✓ |
| Canon EOS R | ✓ | ✓ | – | ✓ |
| Canon EOS RP | ✓ | ✓ | – | ✓ |
| Canon EOS R3 | ✓ | ✓ | – | ✓ |
| Canon EOS R5 | ✓ | ✓ | – | ✓ |
| Canon EOS R5 Mark II | ✓ | ✓ | – | ✓ |
| Canon EOS R6 | ✓ | ✓ | – | ✓ |
| Canon EOS R6 Mark II | ✓ | ✓ | – | ✓ |
| Canon EOS R6 Mark III | ✓ | ✓ | – | ✓ |
| Canon EOS R7 | ✓ | ✓ | – | ✓ |
| Canon EOS R8 | ✓ | ✓ | – | ✓ |
| Canon EOS R10 | ✓ | ✓ | – | ✓ |
| Canon EOS R50 | ✓ | ✓ | – | ✓ |
| Canon EOS R50 V | ✓ | ✓ | – | ✓ |
| Canon EOS R100 | ✓ | ✓ | – | ✓ |
| Nikon Z 9 | ✓ | ✓ | – | ✓ |
| Nikon Z 8 | ✓ | ✓ | – | ✓ |
| Nikon Z 7II | ✓ | ✓ | – | ✓ |
| Nikon Z 6II | ✓ | ✓ | – | ✓ |
| Nikon Z 6 | ✓ | ✓ | – | ✓ |
| Nikon Z 5 | ✓ | ✓ | – | ✓ |
| Nikon Z f | ✓ | ✓ | – | ✓ |
| Nikon Z fc | ✓ | ✓ | – | ✓ |
| Nikon Z 50 | ✓ | ✓ | – | ✓ |
| Nikon Z 30 | ✓ | ✓ | – | ✓ |
| Nikon Z6III | ✓ | ✓ | – | ✓ |
| Nikon Z50II | ✓ | ✓ | – | ✓ |
| Nikon Z5II | – | – | – | ✓ |
| Nikon D850 | ✓ | ✓ | – | ✓ |
| Nikon D500 | ✓ | ✓ | – | ✓ |
| Fujifilm X-H2S | ✓ | – | – | – |
| Fujifilm X-H2 | ✓ | – | – | – |
| Fujifilm X-T5 | ✓ | – | – | – |
| Fujifilm X-T50 | ✓ | – | – | ✓ |
| Fujifilm X-T4 | ✓ | – | – | – |
| Fujifilm X-T3 | ✓ | – | – | – |
| Fujifilm X-T30 III | ✓ | – | – | ✓ |
| Fujifilm X-T30 II | ✓ | – | – | – |
| Fujifilm X-S20 | ✓ | – | – | – |
| Fujifilm X-S10 | ✓ | – | – | – |
| Fujifilm X-M5 | ✓ | – | – | ✓ |
| Fujifilm X-E5 | ✓ | – | – | ✓ |
| Fujifilm X-E4 | ✓ | – | – | – |
| Fujifilm X-Pro3 | ✓ | – | – | – |
| Fujifilm X100VI | ✓ | – | – | ✓ |
| Fujifilm X100V | ✓ | – | – | – |
| Fujifilm GFX100 II | ✓ | – | – | ✓ |
| Fujifilm GFX100S II | ✓ | – | – | ✓ |
| Fujifilm GFX100S | ✓ | – | – | – |
| Fujifilm GFX100RF | ✓ | – | – | ✓ |
| Fujifilm GFX 100 | – | – | – | – |
| Fujifilm GFX50S II | ✓ | – | – | – |
| Fujifilm X-T30 | ✓ | – | – | – |
| Fujifilm GFX 50R | ✓ | – | – | – |
| Fujifilm GFX 50S | – | – | – | – |
| Fujifilm X-H1 | ✓ | – | – | – |
| Fujifilm X-T2 | ✓ | – | – | – |
| Fujifilm X-T20 | ✓ | – | – | – |
| Fujifilm X-T200 | ✓ | – | – | – |
| Fujifilm X-T100 | ✓ | – | – | – |
| Fujifilm X-Pro2 | ✓ | – | – | – |
| Fujifilm X-E3 | – | – | – | – |
| Fujifilm X-E2S | ✓ | – | – | – |
| Fujifilm X-A7 | ✓ | – | – | – |
| Fujifilm X-A5 | ✓ | – | – | – |
| Fujifilm X-A3 | ✓ | – | – | – |
| Fujifilm X-A10 | ✓ | – | – | – |
| Fujifilm X100F | – | – | – | – |
| Fujifilm X70 | ✓ | – | – | – |
| Fujifilm XF10 | – | – | – | – |
| OM System OM-1 | ✓ | ✓ | – | – |
| OM System OM-1 Mark II | – | – | – | – |
| OM System OM-3 | – | – | – | – |
| OM System OM-5 | ✓ | ✓ | – | – |
| OM System OM-5 Mark II | ✓ | ✓ | – | – |
| Olympus E-M1X | – | – | – | – |
| Olympus E-M1 Mark III | – | – | – | – |
| Olympus E-M1 Mark II | ✓ | – | – | – |
| Olympus E-M5 Mark III | ✓ | – | – | – |
| Olympus E-M10 Mark IV | – | – | – | – |
| Olympus PEN E-P7 | ✓ | – | – | – |
| Olympus PEN-F | – | – | – | – |

Canon と Nikon のカメラでは、Handpic は AF 点をメーカーノート（`AFInfo2`）から読みます。複数の AF 点にピントが合っている場合は、マークがそのすべてを囲みます。Nikon Z 8 では、飛んでいる鳥を含むサンプルでマークが被写体に重なります。Nikon Z5II のサンプルには AF 位置がありませんでした（3 枚とも AF-A で位置なし）。このためこの機種は未確認です。Canon EOS R6 では、顔優先＋追尾で撮ったサンプルで、縦位置のものも含めてマークが被写体に重なります。Nikon D850 と D500（`AFInfo2` のバージョン `0101`）では、Handpic はライブビュー（コントラスト検出）AF の AF 点を読みます。これは同じバージョンを書き込む Nikon D5 のライブビューのサンプルで確認しました。ファインダー撮影（位相差検出 AF）では、カメラは使った AF 点の AF グリッド上の名前だけを記録します。D850、D500、D7500、D5600 では、Handpic はカメラごとの各 AF 点の位置の対応表（Lightroom プラグイン [Focus Points](https://github.com/musselwhizzle/Focus-Points) のもの、Apache-2.0）でそれを画面上に置き、マークとその枠が使われた AF 点を囲みます。この 4 機種の中央以外で AF したサンプルでは、マークが被写体に重なります（D500 ではサギの目、D850 と D7500 では顔）。ほかの Nikon の一眼レフのファインダー撮影には AF 点はありません。

HDR PQ をオンにして撮った CR3 ファイル（HEIF）には、JPEG の代わりに HEVC の画像が入っています。Handpic は 1620x1080 の HEVC プレビューをデコードして sRGB にトーンマッピングするので、ほかのファイルと同じようにサムネイル、プレビュー、シャープネスのスコアが得られます。フルサイズの画像はデコードしないため、こうしたファイルの等倍表示（`z`）はセンサーの画素ではなく、1620x1080 のプレビューを切り出したものになります。

Fujifilm のカメラでは、Handpic は AF 点をメーカーノート（`FocusPixel`）から読みます。これは枠のサイズを持たない点です。X-T3 では、オートフォーカスで撮ったサンプルで、縦位置のものも含めて AF 点が被写体に重なります。GFX 100 は未確認です。オートフォーカスのサンプル 1 枚では AF 点が被写体の横の背景にあり、ほかはマニュアルフォーカスで撮られていて、Handpic はそれを AF 点なしとして扱います。X-E3、X100F、XF10、GFX 50S のサンプルもすべてマニュアルフォーカスです。1 秒未満の撮影時刻は、サンプルに記録されていたとおりに印を付けています。1920x1280 の古い X シリーズのカメラはどれも記録しません。

RAF にはセンサーの解像度より小さい埋め込み JPEG が 1 つ入っています。どの Fujifilm のカメラでも、これがプレビューと等倍表示になります。等倍表示はセンサーの画素ではなく、その JPEG を元のサイズで表示します。古い X シリーズのカメラも開けますが、埋め込み JPEG が 1920x1280 なので、等倍表示は画素レベルの確認ではなく、その小さな JPEG になります。

| 埋め込み JPEG のサイズ | Fujifilm のカメラ |
|---|---|
| 4416x2944 | X-H2S, X-H2, X-T5, X-T50, X-T4, X-T3, X-T30 III, X-T30 II, X-T30, X-S20, X-S10, X-M5, X-E5, X-E4, X-Pro3, X100VI, X100V |
| 4000x3000 | GFX100 II, GFX100S II, GFX100S, GFX100RF, GFX 100, GFX50S II, GFX 50R, GFX 50S |
| 1920x1280 | X-H1, X-T2, X-T20, X-T200, X-T100, X-Pro2, X-E3, X-E2S, X-A7, X-A5, X-A3, X-A10, X100F, X70, XF10 |

ORF にはセンサーの解像度より小さい埋め込み JPEG が 1 つ入っていて、ここに載せたどのカメラでも 3200x2400 です。ORF の等倍表示はセンサーの画素ではなく、その JPEG を元のサイズで表示します。

OM System と Olympus のカメラでは、Handpic は AF 点をメーカーノートの CameraSettings から読みます。OM のカメラでは `AFTargetInfo`（640x480 の枠の中のフォーカスエリアで、AF 点と枠のサイズになります）、Olympus のカメラでは `AFPointSelected`（枠のサイズを持たない点）です。OM-1、OM-5、OM-5 Mark II と、E-M1 Mark II、E-M5 Mark III、PEN E-P7 のサンプルで AF 点が被写体に重なり、E-M1 Mark II では縦位置のものも重なります。マニュアルフォーカスの写真は点を記録せず、OM のカメラはピントが合わなかったときにフォーカスエリアを空にするので、どちらも AF 点がありません。OM-1 Mark II、OM-3、E-M1 Mark III のサンプルはどれも AF を使っておらず、E-M1X、E-M10 Mark IV、PEN-F のサンプルははっきりした被写体のない場面に点があるため、これらのカメラは未確認です。これらのカメラのサンプルはどれも 1 秒未満の撮影時刻を記録していないので、連写は秒単位でまとまります。高いコマ速で撮った連写は、1 秒の中で分けられません。

Sony α9 III のサンプルはすべてマニュアルフォーカスで撮られていて、Handpic はそれを AF 点なしとして扱うため、未確認です。Sony α7CR では、縦位置に AF-C で撮ったサンプルでマークが被写体に重なります。顔追尾を記録した α7CR のサンプルはありません。残りの Sony のカメラで、顔追尾の列の `–` は、そのカメラのサンプルに顔追尾が記録されていなかったという意味で、カメラにその機能がないという意味ではありません。顔追尾が記録されていても、枠の下に顔があるとは限りません。α6700 のサンプルのうち 2 枚は、何もない背景と、市場の屋台に並んだパンの上に枠があるのに顔追尾を記録しています。また、AF 点がちょうどセンサーの中心にあるときは追尾が一度も合焦しなかったものとして、Handpic は枠を無視します。

Sony α9 II、α7R IV、α7R IVA、α7C、α6400、α6600、ZV-E10 にはフルサイズの埋め込み JPEG がなく、1616x1080 のプレビュー（ZV-E10 は 1920x1080）と 160x120 のサムネイルしか入っていません。これらのカメラの等倍表示は、ORF と同じく、センサーの画素ではなくそのプレビューを元のサイズで表示します。

縦位置は α6400A（ILCE-6400A）のサンプル（Exif の `Orientation` が 8）で確認しました。Handpic はこのファイルを正しい向きで表示し、フォーカスマークは被写体の上に来ます。画像と AF 点の回転はどの Sony のカメラでも同じ処理なので、ほかのカメラは個別には確認していません。

上の表の Leica、Pentax、Ricoh、Apple、Google、Samsung のカメラは DNG を書き出します。これらのサンプルはどれも AF 点、AF 枠のサイズ、顔追尾を記録していません。Pentax と Ricoh のカメラはレンズをメーカーノートにしか記録しませんが、Handpic はそこから読み、ExifTool のレンズ名で表示します (電子接点のないレンズは `K or M Lens` のようにその種類で表示されます)。Pixel 7 Pro のサンプルの埋め込み JPEG は 1280x964 で、長辺がちょうど下限の 1280 px です。

Leica M（Typ 240）と M Monochrom（Typ 246）は表に載せていません（どちらも 2016 年より前の発売です）が、DNG は開けます。DNG のプレビューには 160x120 の JPEG しか入っていないので、Handpic はメーカーノートにある 1472x976 の JPEG をプレビューと等倍表示に使います。等倍表示は ORF と同じく、その JPEG を元のサイズで表示します。Handpic がこの JPEG を読むようになる前にインデックスしたフォルダーは、ファイルが変わるかキャッシュを消去する（設定の `Cache` ページの `Clear Cache`）まで、160x120 のサムネイルと、それで測った値のままです。

- **AF 点**: フォーカスマークがそこに描かれ、等倍ピントチェックがそこを中心に開き、シャープネスはその周辺で測ります。このとき顔は、AF 点がどの顔の外にあっても無視します。AF 点がなければフォーカスマークは表示されず、等倍ピントチェックは画面の中心で開き、シャープネスは検出した顔の両目の間で、顔がなければ最もシャープな領域で測ります。フォーカスモードを記録するカメラ（Sony）でマニュアルフォーカスで撮った写真は AF 点なしとして扱います。DMF で撮った写真と、フォーカスモードを記録しないカメラの写真はそう扱いません。
- **AF 枠のサイズと顔追尾**: 両方があれば、シャープネスはカメラの瞳 AF 枠で測ります。顔検出に頼らないので、これが最も確実です。スコアはカメラがピントを合わせた目で測られ、Handpic 自身の顔検出が顔を見逃しても変わりません。AF 枠のサイズがない顔追尾には、この利点はありません。シャープネスはいつもどおり AF 点の周辺で測ります。どちらもフォーカスマークの色は変えません。マークの色を決める、AF 点に最も近い顔の目にピントが合っている確率は、Handpic の顔検出から求めます。α7 V では、AF が後頭部にあるときも `Face tracking` が記録されます。これはカメラが人の頭を認識したという意味で、厳密に顔や目を認識したという意味ではありません。メタペインの `AF tracking` の行にこの値が表示されます。
- **1 秒未満の撮影時刻**: 直前のコマから 1 秒以内のコマが連写になります。これがない場合はコマを秒単位でまとめるので、直前のコマから 2 秒近く後に撮った写真も同じ連写に入ることがあります。
