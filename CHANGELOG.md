# Changelog

## [4.3.1](https://github.com/sebastian-software/ferromark/compare/v4.3.0...v4.3.1) (2027-01-02)


### Performance Improvements

* **parser:** look for definition lists without stopping at colons ([#719](https://github.com/sebastian-software/ferromark/issues/719)) ([22dd5ef](https://github.com/sebastian-software/ferromark/commit/22dd5efb1cf2db16ade37a2a264c86ee1592746e))

## [4.3.0](https://github.com/sebastian-software/ferromark/compare/v4.2.1...v4.3.0) (2027-01-02)


### Features

* **node:** render many documents in the background ([#716](https://github.com/sebastian-software/ferromark/issues/716)) ([39bef56](https://github.com/sebastian-software/ferromark/commit/39bef568f43d1081d3255da92e5231df32feaa9a))


### Bug Fixes

* **node:** keep bold and italic code with a light and dark theme ([#713](https://github.com/sebastian-software/ferromark/issues/713)) ([39bb66c](https://github.com/sebastian-software/ferromark/commit/39bb66cb5ffbd0666344da57f2628e3ddc77c22d))


### Performance Improvements

* **node:** highlight code about twice as fast ([#715](https://github.com/sebastian-software/ferromark/issues/715)) ([8a37487](https://github.com/sebastian-software/ferromark/commit/8a374871ad552ef9dbc3cf12979ee465e44c410d))

## [4.2.1](https://github.com/sebastian-software/ferromark/compare/v4.2.0...v4.2.1) (2027-01-02)


### Performance Improvements

* **html:** filter disallowed tags without restarting the search ([#711](https://github.com/sebastian-software/ferromark/issues/711)) ([9420e76](https://github.com/sebastian-software/ferromark/commit/9420e76f3ceae269a5914d7adea4e7b68a11ef68))

## [4.2.0](https://github.com/sebastian-software/ferromark/compare/v4.1.0...v4.2.0) (2027-01-01)


### Features

* **homepage:** build Ferromark on the shared Ferramenta magazine components ([#639](https://github.com/sebastian-software/ferromark/issues/639)) ([b9520c7](https://github.com/sebastian-software/ferromark/commit/b9520c7485cc9d2db8bbe90178a9eccf2b2c169e))
* **homepage:** illustrate Ferromark chapters with the field guide in print ([#642](https://github.com/sebastian-software/ferromark/issues/642)) ([24314ba](https://github.com/sebastian-software/ferromark/commit/24314ba9e17a3a2965b12c41fbb52c2e17634f87))
* **homepage:** open Ferromark with the typesetting press ([#641](https://github.com/sebastian-software/ferromark/issues/641)) ([b97dd20](https://github.com/sebastian-software/ferromark/commit/b97dd208c51b3f7753f0ad1dc6bbf20c5e7e2fcd))


### Bug Fixes

* address review findings in rollback, Ferrigura JSX, and autolink ([92748b0](https://github.com/sebastian-software/ferromark/commit/92748b0d8b3ed59b58a708fea7f20470ca69b112))
* **benchmarks:** bring the runtime-profile harness back to the current core ([#704](https://github.com/sebastian-software/ferromark/issues/704)) ([e5d7996](https://github.com/sebastian-software/ferromark/commit/e5d7996eb6f631f4858cf314d28a58508ded0f2c))
* **benchmarks:** build the paired workers against the current core ([#671](https://github.com/sebastian-software/ferromark/issues/671)) ([cb7ac5f](https://github.com/sebastian-software/ferromark/commit/cb7ac5f2f32c52ad6cc86f9cb1306da43ed58504))
* **benchmarks:** expect the M5 Pro that Blacksmith Macs have now ([#706](https://github.com/sebastian-software/ferromark/issues/706)) ([7a20dbc](https://github.com/sebastian-software/ferromark/commit/7a20dbc7e4c01d39cc6ce284fe00cf5bcfefbd55))
* **ci:** prevent Windows shutdown races in native conversion checks ([#670](https://github.com/sebastian-software/ferromark/issues/670)) ([24ddf69](https://github.com/sebastian-software/ferromark/commit/24ddf69ca4467ca825fa17c24dab96006f88aba7))
* **deps:** override vite to the patched releases ([74b0527](https://github.com/sebastian-software/ferromark/commit/74b05274512fe16bfe40ecb010f15cd830e0bf78))
* enforce canonical rollback suffixes and exact Ferrigura JSX fallback ([ab7f5b9](https://github.com/sebastian-software/ferromark/commit/ab7f5b932735f86b1fb677909cdb2754bc63feae))
* **html,node:** trim oversized heading/footnote buffers and split preset test ([bd10c64](https://github.com/sebastian-software/ferromark/commit/bd10c64e998ea0c0f44d1d8d17fcee60f9ba34e5))
* **html:** clear document state before shrinking retained renderer buffers ([0ab2f92](https://github.com/sebastian-software/ferromark/commit/0ab2f9292dfa78416e57f1f7edaee35c3a93ba79))
* keep one-line JSX children inline ([#626](https://github.com/sebastian-software/ferromark/issues/626)) ([004ef44](https://github.com/sebastian-software/ferromark/commit/004ef44724437cc35735592053f35e80df81b9c7))
* **node:** address PR [#632](https://github.com/sebastian-software/ferromark/issues/632) review findings and typecheck errors ([312be63](https://github.com/sebastian-software/ferromark/commit/312be635f7ea0f273feef0e5fdf2a0ce3a47a165))
* **parser:** look for a code span's closer once per run length ([#695](https://github.com/sebastian-software/ferromark/issues/695)) ([b3cc378](https://github.com/sebastian-software/ferromark/commit/b3cc37876ccba7666cab3d2d5d38fe8cbad46296))
* **parser:** search for script span closers in linear time ([#691](https://github.com/sebastian-software/ferromark/issues/691)) ([3d856d6](https://github.com/sebastian-software/ferromark/commit/3d856d6773c45919560722c9c2878f485dcba59d))
* **transforms:** address review findings on spans, github scan, and arena reuse ([5e50339](https://github.com/sebastian-software/ferromark/commit/5e5033957a8f23da577129a283aa1f8dd2c79096))


### Performance Improvements

* eliminate speculative parser work and optimize HTML/JSX renderers ([d58f76a](https://github.com/sebastian-software/ferromark/commit/d58f76aba602ecd1f83e29c15e7ef0e5c90c9316))
* harden parser scaling and optimize renderers, transforms, and N-API ([#629](https://github.com/sebastian-software/ferromark/issues/629)) ([fef7eed](https://github.com/sebastian-software/ferromark/commit/fef7eed31cf0bac95cf5e421dc1fcabbf7a41b82))
* **html:** check sanitized URLs with fewer passes ([#678](https://github.com/sebastian-software/ferromark/issues/678)) ([df855a8](https://github.com/sebastian-software/ferromark/commit/df855a8712c937fc9d00cc2c3c9275a3313d1014))
* **html:** escape text, attributes, and URLs in one pass ([#687](https://github.com/sebastian-software/ferromark/issues/687)) ([fe4607e](https://github.com/sebastian-software/ferromark/commit/fe4607e3f5b017b1b8a11f306446e299065a8465))
* **html:** find abbreviation starts with a byte table ([#679](https://github.com/sebastian-software/ferromark/issues/679)) ([3e987d7](https://github.com/sebastian-software/ferromark/commit/3e987d7342d396b38f43923d87c50aa7863d5e04))
* **html:** find bare URLs while escaping text ([#689](https://github.com/sebastian-software/ferromark/issues/689)) ([46d5703](https://github.com/sebastian-software/ferromark/commit/46d5703ad8df33c53c15a58dc0f036389d008b67)), closes [#657](https://github.com/sebastian-software/ferromark/issues/657)
* **jsx:** escape JavaScript strings in one pass ([#700](https://github.com/sebastian-software/ferromark/issues/700)) ([1a3f0af](https://github.com/sebastian-software/ferromark/commit/1a3f0af55532bc1215d16d90f27cfdc5bc33e88c))
* **jsx:** resolve source positions in linear time ([#672](https://github.com/sebastian-software/ferromark/issues/672)) ([605fd52](https://github.com/sebastian-software/ferromark/commit/605fd52a1736299ce29e36028c59c7c5c2a9ec9e))
* **jsx:** stop copying raw HTML before writing it ([#701](https://github.com/sebastian-software/ferromark/issues/701)) ([cd7e19a](https://github.com/sebastian-software/ferromark/commit/cd7e19aff2715e075a889b9ebf3f51080b288f82))
* **jsx:** write static markup and plain text without rescanning ([#673](https://github.com/sebastian-software/ferromark/issues/673)) ([b5409fc](https://github.com/sebastian-software/ferromark/commit/b5409fceb557ff4fa55c413a4b075950fd40436f))
* **jsx:** write tags and line feeds without scanning them ([#702](https://github.com/sebastian-software/ferromark/issues/702)) ([37f4116](https://github.com/sebastian-software/ferromark/commit/37f411640c33c5717608b471d819b0d98a2694ff))
* **mdx:** skip plain text when finding a paragraph's end ([#677](https://github.com/sebastian-software/ferromark/issues/677)) ([da4ca76](https://github.com/sebastian-software/ferromark/commit/da4ca76183d1e7f5ebf8ff67f74ee58ca9e7b9d3))
* **node:** compile JSX bodies twice as fast by sending mappings as one array ([#696](https://github.com/sebastian-software/ferromark/issues/696)) ([23f7ef9](https://github.com/sebastian-software/ferromark/commit/23f7ef9c96ed6a780f314a887090f8dd4c59baed)), closes [#663](https://github.com/sebastian-software/ferromark/issues/663)
* **node:** optimize N-API input, hooks, options, and memory retention ([ea5473b](https://github.com/sebastian-software/ferromark/commit/ea5473b64b9cddbcf9ff23b396c604fb287a2d97))
* **node:** read mostly ASCII strings without N-API's slow encoder ([#681](https://github.com/sebastian-software/ferromark/issues/681)) ([4e99032](https://github.com/sebastian-software/ferromark/commit/4e99032b2ef5a9ad2c31be866b4b6aaef686a6a3))
* **node:** return long texts without N-API's slow decoder everywhere ([#697](https://github.com/sebastian-software/ferromark/issues/697)) ([f0e9241](https://github.com/sebastian-software/ferromark/commit/f0e9241555dbd3fb98a9650a1366e3c130bfe928))
* **node:** return non-ASCII HTML without N-API's slow decoder ([#680](https://github.com/sebastian-software/ferromark/issues/680)) ([8119554](https://github.com/sebastian-software/ferromark/commit/81195544cd6716123f6983686b5dfd7add094c45))
* **node:** train the addons on JSX, MDX, text extraction, and passes ([#694](https://github.com/sebastian-software/ferromark/issues/694)) ([78d510b](https://github.com/sebastian-software/ferromark/commit/78d510b0d51fa54a89b9f967407ae2def8d206b9)), closes [#666](https://github.com/sebastian-software/ferromark/issues/666)
* **node:** train the musl addons for their own triple ([#693](https://github.com/sebastian-software/ferromark/issues/693)) ([94ea582](https://github.com/sebastian-software/ferromark/commit/94ea58280e3e63e55059278e464c0c22ca036bcc)), closes [#666](https://github.com/sebastian-software/ferromark/issues/666)
* **parser:** keep what the first look at a table row finds ([#692](https://github.com/sebastian-software/ferromark/issues/692)) ([002f4c2](https://github.com/sebastian-software/ferromark/commit/002f4c2680cf45a001807c5c6cb70c50416b36f8)), closes [#658](https://github.com/sebastian-software/ferromark/issues/658)
* **parser:** rule out autolinks with one search for rare pairs ([#690](https://github.com/sebastian-software/ferromark/issues/690)) ([1e2c006](https://github.com/sebastian-software/ferromark/commit/1e2c006809046ba75c43efbce9420a31e17cdcee))
* **projection:** find source lines only for removals ([#698](https://github.com/sebastian-software/ferromark/issues/698)) ([cbfb5de](https://github.com/sebastian-software/ferromark/commit/cbfb5de65490f368b6e4be1ef67850f62e99c1b4))
* **references:** pass over text that has no link ([#703](https://github.com/sebastian-software/ferromark/issues/703)) ([e31db74](https://github.com/sebastian-software/ferromark/commit/e31db7433b097e2a3920e07a02c185bdce011bb1))
* reuse footnote slug allocation in outlines ([#624](https://github.com/sebastian-software/ferromark/issues/624)) ([344b6a0](https://github.com/sebastian-software/ferromark/commit/344b6a08584e9d71e0456c665b7c4bd6bc93782c))
* **text:** copy normalized prose runs in extract_text ([#676](https://github.com/sebastian-software/ferromark/issues/676)) ([d28666c](https://github.com/sebastian-software/ferromark/commit/d28666c0c4ac53b7d115880bedda6620a8f35f3b))
* **text:** read ordinary prose eight bytes at a time ([#699](https://github.com/sebastian-software/ferromark/issues/699)) ([e1a0e74](https://github.com/sebastian-software/ferromark/commit/e1a0e74cc3aeda0bbb38ee9673fb1cb4191cb511))
* **transforms:** look up raw HTML text by bisection ([#674](https://github.com/sebastian-software/ferromark/issues/674)) ([aa9ea7a](https://github.com/sebastian-software/ferromark/commit/aa9ea7a4f53bcf4dfcd0653d5fb4323382978da0))
* **transforms:** pack emoji table and optimize transform passes ([26fcb26](https://github.com/sebastian-software/ferromark/commit/26fcb26cc2881f07c8c79dbbb3f317555a517f44))
* **transforms:** skip plain text runs in the typography pass ([#675](https://github.com/sebastian-software/ferromark/issues/675)) ([ded3dee](https://github.com/sebastian-software/ferromark/commit/ded3dee31bc320f11b5daf3ac10c905c017e7f0d))

## [4.1.0](https://github.com/sebastian-software/ferromark/compare/v4.0.0...v4.1.0) (2026-11-11)


### ⚠ BREAKING CHANGES

* **ferrigura:** The optional public Rust API now uses Ferrigura 0.7 types. Published Ferromark 4.0.0 used 0.4; unreleased main used 0.6. Upgrade a direct ferrigura dependency to 0.7 or construct renderers via ferromark::ferrigura.

### Features

* **ferrigura:** support caller-owned fonts with Ferrigura 0.7 ([e317d04](https://github.com/sebastian-software/ferromark/commit/e317d04e71624c859428a5cc8f9f9c059a2f2e53)), closes [#614](https://github.com/sebastian-software/ferromark/issues/614)
* **ferrigura:** write diagram colors as light-dark() with Ferrigura 0.6 ([04b4bc9](https://github.com/sebastian-software/ferromark/commit/04b4bc9dc4a60960a815b80335bb51b93a27cd3b))
* **ferrigura:** write diagram colors as light-dark() with Ferrigura 0.6 ([7371d96](https://github.com/sebastian-software/ferromark/commit/7371d96c74e88c865751f27fa92aff2c02d48d98))
* GitHub as the header's mark, on Ardo 6.4 ([#603](https://github.com/sebastian-software/ferromark/issues/603)) ([bc19db4](https://github.com/sebastian-software/ferromark/commit/bc19db48769fc90405df61b89b8460978b197dc6))
* **homepage:** adopt the Monografie page system ([664821e](https://github.com/sebastian-software/ferromark/commit/664821e63ff1ef099b898d86075e6b1788b61919))
* **homepage:** adopt the Monografie page system ([fe9eabd](https://github.com/sebastian-software/ferromark/commit/fe9eabd96f4749eaa0fa4d3f0e5883ba7f7c062b))


### Bug Fixes

* **homepage:** pin ferramenta-family with the Monografie fixes ([af7679b](https://github.com/sebastian-software/ferromark/commit/af7679b52159a3972c23f8e664ec2bc30b13373e))
* **homepage:** pin ferramenta-family with the Monografie fixes ([226f0c4](https://github.com/sebastian-software/ferromark/commit/226f0c476729e1106bb5abd0f5f60354389d828f))
* **homepage:** resolve the family package over HTTPS ([ba7a967](https://github.com/sebastian-software/ferromark/commit/ba7a96799ce770162b99262b350cad915727063a))
* **homepage:** retain sample provenance through release preparation ([a5bfa5e](https://github.com/sebastian-software/ferromark/commit/a5bfa5e8e3bec81e586938c2e7c9657581c54a36)), closes [#618](https://github.com/sebastian-software/ferromark/issues/618)
* **homepage:** show one menu on narrow guide pages ([3847ee0](https://github.com/sebastian-software/ferromark/commit/3847ee02b5ab538fb9278296bb0e71f4695e28cb))
* keep table text off the frame ([#604](https://github.com/sebastian-software/ferromark/issues/604)) ([7b4060f](https://github.com/sebastian-software/ferromark/commit/7b4060facd5609985ae4c8ebdd716ecf443a92f9))


### Miscellaneous Chores

* **release:** coordinate internal Ferrigura adoption in 4.1 ([b46c475](https://github.com/sebastian-software/ferromark/commit/b46c47555e383a213e690c495996f5979827ed1f)), closes [#614](https://github.com/sebastian-software/ferromark/issues/614)

## [4.0.0](https://github.com/sebastian-software/ferromark/compare/v3.7.0...v4.0.0) (2026-11-05)


### ⚠ BREAKING CHANGES

* **node:** CodeHighlightInput has a new public `span` field, and whole-block code callbacks receive a fourth `block` argument. createDiagramCodeRenderer returns { html } instead of a string.
* **node:** make native code engines opt-in
* **node:** make native code engines opt-in ([#574](https://github.com/sebastian-software/ferromark/issues/574))

### Features

* **homepage:** adopt Ferra design and Ardo 6 ([9f7e457](https://github.com/sebastian-software/ferromark/commit/9f7e45729ed0322b64045aeec8ab457c9a8967b2))
* **homepage:** adopt the image-first editorial cover ([f742432](https://github.com/sebastian-software/ferromark/commit/f7424329ea0374c16e8e0211e86e02d8562020ea))
* **homepage:** adopt the shared image-first editorial design ([a9b407e](https://github.com/sebastian-software/ferromark/commit/a9b407e1e5e647a00cc9903a69b767a1af64b44d))
* **homepage:** focus benchmark evidence and simplify getting started ([8e92431](https://github.com/sebastian-software/ferromark/commit/8e924312b96d943ee3d913fe6114966e937ef82a))
* **homepage:** focus benchmark evidence and simplify getting started ([a0998eb](https://github.com/sebastian-software/ferromark/commit/a0998eba737af8eb3d95af6a86a1e89aeea13ead))
* **homepage:** use shared editorial and reading layouts ([f64b3b1](https://github.com/sebastian-software/ferromark/commit/f64b3b1a89f0e77a6dd2e890faaafbc6d1252a2e))
* integrate Ferrigura as an optional crate feature like Ferriki ([3a1040d](https://github.com/sebastian-software/ferromark/commit/3a1040d1cf9b83939c771dfc9ca2550ec213db42))
* **mermaid:** complete deterministic static SVG rendering ([#575](https://github.com/sebastian-software/ferromark/issues/575)) ([6ee1647](https://github.com/sebastian-software/ferromark/commit/6ee1647d8ffcb1b7469ae26120daa1d829af5675))
* **node:** inject Ferriki and Ferrigura through the same code hooks ([db897e9](https://github.com/sebastian-software/ferromark/commit/db897e9a595b39d672db7f26e6babf96942a9a65))
* **node:** pass code hooks to standalone code blocks ([42c4dbd](https://github.com/sebastian-software/ferromark/commit/42c4dbd9cf519079ccf975fe063451a281e7d70c))
* **node:** pass code hooks to standalone code blocks ([0c7e887](https://github.com/sebastian-software/ferromark/commit/0c7e88736fd9441263e7f55359ceb0453af5b327))
* **site:** show documentation sections as a rotated rail ([2aeca28](https://github.com/sebastian-software/ferromark/commit/2aeca2883113aedf95ba7ba1d8423a8d7d36ac00))
* **site:** show documentation sections as a rotated rail ([22f2585](https://github.com/sebastian-software/ferromark/commit/22f258546a88d0010ca9b2da95801370a7244b8a))


### Bug Fixes

* **homepage:** adopt compact shared mobile layouts ([a7dc7ec](https://github.com/sebastian-software/ferromark/commit/a7dc7ec7cd0a054ff6e4d9444b55f2e4322054a1))
* **homepage:** adopt lightly textured metadata footers ([3e13386](https://github.com/sebastian-software/ferromark/commit/3e1338664fe2f1348d7981b367147f31deefa58e))
* **homepage:** adopt lightly textured metadata footers ([7daea53](https://github.com/sebastian-software/ferromark/commit/7daea53815f825e69655b8674e2e680a6bd0d8f3))
* **homepage:** adopt matching card grid gutters ([a5b2843](https://github.com/sebastian-software/ferromark/commit/a5b28438268366594e871b44c0cf61342741fe8e))
* **homepage:** adopt warm metadata footers ([bf7fc22](https://github.com/sebastian-software/ferromark/commit/bf7fc228486b945c47c85a6e62c8a9859daa5e47))
* **homepage:** adopt warm metadata footers ([e28d547](https://github.com/sebastian-software/ferromark/commit/e28d54787941540b1e3f9ddd4a510c74c4613bfa))
* **homepage:** improve mobile spacing and tables ([87b3cde](https://github.com/sebastian-software/ferromark/commit/87b3cdec845fe88fc1037a641f56dbd49a69834a))
* **homepage:** keep generated benchmark content reproducible ([33baa2f](https://github.com/sebastian-software/ferromark/commit/33baa2f0b74c2b4f2c4723417776b38acf05dc57))
* **homepage:** match vertical and horizontal card gutters ([ab0c596](https://github.com/sebastian-software/ferromark/commit/ab0c5968c31a4a8df3233139ab901fa5a1890e01))
* **homepage:** preserve generated benchmark guide boundaries ([dbe90a4](https://github.com/sebastian-software/ferromark/commit/dbe90a4a0dc24ea26eb680ffd9e7afe171aa67e3))
* **homepage:** preserve nested metadata text contrast ([edcd3b6](https://github.com/sebastian-software/ferromark/commit/edcd3b682e480ece33459d9dafa1259f9a2b67a5))
* **homepage:** preserve nested metadata text contrast ([b6eb82f](https://github.com/sebastian-software/ferromark/commit/b6eb82fa994423e2052045f669491b093f400a7d))
* **node:** make native code engines opt-in ([2a82065](https://github.com/sebastian-software/ferromark/commit/2a8206568619880231cee200d7e8fbbc5fbc8eae))
* **node:** make native code engines opt-in ([#574](https://github.com/sebastian-software/ferromark/issues/574)) ([2a82065](https://github.com/sebastian-software/ferromark/commit/2a8206568619880231cee200d7e8fbbc5fbc8eae))
* **node:** satisfy CI contracts for the code hooks ([59f37c6](https://github.com/sebastian-software/ferromark/commit/59f37c66860ed71ff94cdb499f78a72c8d03fac1))
* **site:** adopt compact code blocks and unframed docs ([#589](https://github.com/sebastian-software/ferromark/issues/589)) ([7cdd17d](https://github.com/sebastian-software/ferromark/commit/7cdd17d16304fa36e340ced01c4e5b0276ee73d6))

## [3.7.0](https://github.com/sebastian-software/ferromark/compare/v3.6.0...v3.7.0) (2026-10-27)


### Features

* add native code plugins and optional Mermaid rendering ([a38a23d](https://github.com/sebastian-software/ferromark/commit/a38a23d57d308cc969d0308edad3561172cf7a58))
* finish native plugin distribution and release validation ([2fc2102](https://github.com/sebastian-software/ferromark/commit/2fc210273e9b0dd7f171e6a5abf9f8b03c209dfe))


### Bug Fixes

* **ci:** repair native package and diagnostic checks ([928fcf5](https://github.com/sebastian-software/ferromark/commit/928fcf55c0fced53f14a61f8d2d33595dd47b096))
* **node:** use symlink-safe shared native CLI ([752f9ab](https://github.com/sebastian-software/ferromark/commit/752f9abe6ef94e68118322d6e569c7075135b292))
* **parser:** memoize failed MDX link probes ([86d0e80](https://github.com/sebastian-software/ferromark/commit/86d0e80ba3011c3b49cb728fb1fff47e15aee64f))

## [3.6.0](https://github.com/sebastian-software/ferromark/compare/v3.5.1...v3.6.0) (2026-10-24)


### Features

* expose AST metadata and typed MDX diagnostics ([#566](https://github.com/sebastian-software/ferromark/issues/566)) ([40f67b3](https://github.com/sebastian-software/ferromark/commit/40f67b3e30e064b58876b5a0e5b8e28ef79732f4))


### Bug Fixes

* bind release jobs and artifacts to one source commit ([a686a6d](https://github.com/sebastian-software/ferromark/commit/a686a6d439e460ce1e1248255e0af863d6bdef34))
* drop parser memos and bound decoded byte input ([f8128eb](https://github.com/sebastian-software/ferromark/commit/f8128ebef89963c27deae33f075cc951e231a575))
* **homepage:** remove sprintf-js production advisory ([903b231](https://github.com/sebastian-software/ferromark/commit/903b2315509191e8499f495a712ccf832548fcfc))
* **homepage:** remove unused Mermaid dependency ([c5a8d1a](https://github.com/sebastian-software/ferromark/commit/c5a8d1a6fa4148358489116105dc0b5216341b51))
* **release:** pass ESLint checks ([d5bea37](https://github.com/sebastian-software/ferromark/commit/d5bea372dcb96372d35da075993f9c319d2fd494))
* **release:** satisfy Node lint rules ([b147605](https://github.com/sebastian-software/ferromark/commit/b147605e5a2cc1f487122b772957bbaa3c88f673))
* sanitize custom autolink destinations ([717b182](https://github.com/sebastian-software/ferromark/commit/717b18279e69957886a6662365ef4b2a09144e87))
* update vulnerable homepage dependencies ([8c253b6](https://github.com/sebastian-software/ferromark/commit/8c253b6635fa22f7b384ed422f517f297b56779b))
* update vulnerable TLS dependencies ([caee7dd](https://github.com/sebastian-software/ferromark/commit/caee7dddc11014c3f591a623ff2a3ff6c3f794f8))

## [3.5.1](https://github.com/sebastian-software/ferromark/compare/v3.5.0...v3.5.1) (2026-10-20)


### Bug Fixes

* **ci:** tolerate delayed npm release visibility ([524dce1](https://github.com/sebastian-software/ferromark/commit/524dce129b07c5f5be62d448e032d354bb766e3f))
* **deps:** adopt ferriki 1.1 for the retired asset CDN route ([#533](https://github.com/sebastian-software/ferromark/issues/533)) ([f1b329b](https://github.com/sebastian-software/ferromark/commit/f1b329b0dea7f2f2bf2bfd8c16f95b149a3be3ec))

## [3.5.0](https://github.com/sebastian-software/ferromark/compare/v3.4.0...v3.5.0) (2026-10-11)


### Features

* extract prepared document text and sections ([bf775b1](https://github.com/sebastian-software/ferromark/commit/bf775b1999665ba34c9bdb078bdb3a3a843fc033))
* extract prepared document text and sections ([810d6de](https://github.com/sebastian-software/ferromark/commit/810d6dee21c4f9c0fd6bee5d84f4d8558d449d68))
* extract references from prepared documents ([558e95f](https://github.com/sebastian-software/ferromark/commit/558e95fb3ee8f374a783b559fdca5646f42b2dba))
* extract references from prepared documents ([0118c52](https://github.com/sebastian-software/ferromark/commit/0118c52dca7221f693d32378a97c631ee1ceb64d))
* project static Markdown from prepared documents ([5017c30](https://github.com/sebastian-software/ferromark/commit/5017c3098e5e5ffdb0da5fe1eae0bfe67f094e60))
* project static Markdown from prepared documents ([92452e8](https://github.com/sebastian-software/ferromark/commit/92452e8706979e61d0b86449fdfdcb6de4329117))


### Bug Fixes

* bind prepared render methods before freezing handles ([ca4c816](https://github.com/sebastian-software/ferromark/commit/ca4c816a57c1b9d009d081dfa0642b773afea9ae))
* make reference provenance tracking opt-in ([1c42673](https://github.com/sebastian-software/ferromark/commit/1c4267355e0d54d761d91bc878f763cb6a5813af))
* plan raw HTML omissions in original source order ([aa589d6](https://github.com/sebastian-software/ferromark/commit/aa589d642ebddc17277b51a28d4f6b494a0e4057))
* preserve reference order after document transforms ([5a25b88](https://github.com/sebastian-software/ferromark/commit/5a25b887933b88e0866824fd7878346f6740810e))
* project raw HTML in original table source order ([01adc7f](https://github.com/sebastian-software/ferromark/commit/01adc7f61363c0d3233e020fa68c3910040ae045))
* reject inherited tracking options outside preparation ([11b3f4d](https://github.com/sebastian-software/ferromark/commit/11b3f4dc314e79ecbec6978cb67388762022de24))
* scope raw HTML text extraction to inline runs ([b8510e6](https://github.com/sebastian-software/ferromark/commit/b8510e69447b83021983d7a9da3551d18fdee329))
* upgrade Ferriki and use public multi-theme tokens ([2df7d36](https://github.com/sebastian-software/ferromark/commit/2df7d3689d4c3324342e690674f69239bf66f02b))


### Performance Improvements

* avoid scalar scans for ordinary autolink source ranges ([2e048a5](https://github.com/sebastian-software/ferromark/commit/2e048a56eb0620b236b285ab415d04fba38bbf46))
* resolve reference source ranges only on demand ([84e46dd](https://github.com/sebastian-software/ferromark/commit/84e46dd2c0fbedba6cada1f1f09569b5f9d93e36))
* share prepared document analysis methods ([f53022d](https://github.com/sebastian-software/ferromark/commit/f53022d029a50ae7185a10ea57cc5b7108c4e603))

## [3.4.0](https://github.com/sebastian-software/ferromark/compare/v3.3.0...v3.4.0) (2026-10-10)


### Features

* **comparison:** measure spec agreement independently of timing ([0c70253](https://github.com/sebastian-software/ferromark/commit/0c70253ba25d1af7e0f0e8d1709a01700cd50850))


### Bug Fixes

* **comparison:** preserve addon CPU defaults and narrow table layout ([0181f1d](https://github.com/sebastian-software/ferromark/commit/0181f1da8e9a45a149831195b03dbee856be0244))

## [3.3.0](https://github.com/sebastian-software/ferromark/compare/v3.2.0...v3.3.0) (2026-10-10)


### Features

* **jsx:** render standalone code blocks ([#515](https://github.com/sebastian-software/ferromark/issues/515)) ([aee1dad](https://github.com/sebastian-software/ferromark/commit/aee1dadee035aa27c79a1484194db3b04d0dabeb))
* **node:** add prepared JSX document API ([#514](https://github.com/sebastian-software/ferromark/issues/514)) ([f10e5e6](https://github.com/sebastian-software/ferromark/commit/f10e5e675df90e038f9bddb94d18250efc6d4384))

## [3.2.0](https://github.com/sebastian-software/ferromark/compare/v3.1.1...v3.2.0) (2026-10-08)


### Features

* emit MDX modules from JsxCompiler ([#510](https://github.com/sebastian-software/ferromark/issues/510)) ([72339e4](https://github.com/sebastian-software/ferromark/commit/72339e4bbeeec2b9e119fa8c75505cd524079a9c))


### Bug Fixes

* **deps:** override vulnerable tinypool and source-map-js ([#511](https://github.com/sebastian-software/ferromark/issues/511)) ([88429ee](https://github.com/sebastian-software/ferromark/commit/88429ee291a1565242051a096fa2a08da00dfb5b))

## [3.1.1](https://github.com/sebastian-software/ferromark/compare/v3.1.0...v3.1.1) (2026-10-03)


### Bug Fixes

* **release:** skip exact npm versions on publication retries ([#508](https://github.com/sebastian-software/ferromark/issues/508)) ([f04aedb](https://github.com/sebastian-software/ferromark/commit/f04aedb86f3d6810145556b1861fecd5e90d9e50))
* **release:** tolerate missing release-please PR output ([#506](https://github.com/sebastian-software/ferromark/issues/506)) ([83c5c21](https://github.com/sebastian-software/ferromark/commit/83c5c219cd363d5f8b1af60b1a17f2ffd587cc18))

## [3.1.0](https://github.com/sebastian-software/ferromark/compare/v3.0.0...v3.1.0) (2026-10-03)


### Features

* add framework-neutral JSX and native Ferriki highlighting ([#502](https://github.com/sebastian-software/ferromark/issues/502)) ([f38aa31](https://github.com/sebastian-software/ferromark/commit/f38aa31069299aff0b1065824f04861db7161280))
* **homepage:** showcase Afterburner and refresh family design ([3cf130b](https://github.com/sebastian-software/ferromark/commit/3cf130b83805ee095d50bea388fbe2a19c729aba))

## [3.0.0](https://github.com/sebastian-software/ferromark/compare/v2.4.0...v3.0.0) (2026-10-01)


### ⚠ BREAKING CHANGES

* Image and Figure AST metadata now uses optional ElementAttributes. The new ParserOptions fields and Node::Figure variant in this feature require a major Rust API release.
* Image and Figure AST metadata now uses optional ElementAttributes. The new ParserOptions fields and Node::Figure variant in this feature require a major Rust API release.
* ParserOptions::wiki_links and the Node.js wikiLinks option are removed. Passing wikiLinks in Node.js throws an unknown-option TypeError.
* **parser:** Adding ParserOptions::guillemet_digraphs changes the exhaustive public ParserOptions struct and requires a major Rust API release.
* Adding the exhaustive Node::Insertion variant and ParserOptions::insertions field changes the public Rust API and requires a major release.
* **parser:** Image and Figure AST metadata now uses optional ElementAttributes. The new ParserOptions fields and Node::Figure variant in this feature require a major Rust API release.
* Image and Figure AST metadata now uses optional ElementAttributes. The new ParserOptions fields and Node::Figure variant in this feature require a major Rust API release.
* Image and Figure AST metadata now uses optional ElementAttributes. The new ParserOptions fields and Node::Figure variant in this feature require a major Rust API release.

### Features

* add Ferromark Flavored Markdown preset ([#480](https://github.com/sebastian-software/ferromark/issues/480)) ([7f0772d](https://github.com/sebastian-software/ferromark/commit/7f0772d63b1101e4e580c48d74f1c65a97d47f79))
* add image attributes and separate captions ([#471](https://github.com/sebastian-software/ferromark/issues/471)) ([f1c6c2b](https://github.com/sebastian-software/ferromark/commit/f1c6c2b8da51ef7bb7d93a3b45a329743b965fcd))
* add opt-in ++text++ syntax for inserted text ([#474](https://github.com/sebastian-software/ferromark/issues/474)) ([9d4eb3b](https://github.com/sebastian-software/ferromark/commit/9d4eb3b6e7a080d5f732980b3372bda4fd4270b1))
* add opt-in automatic abbreviation markup with dictionary overrides ([#475](https://github.com/sebastian-software/ferromark/issues/475)) ([3c93afe](https://github.com/sebastian-software/ferromark/commit/3c93afece8cac4160748b2362abde3961d029d02))
* add optional Ferriki highlighting integration ([5729e4a](https://github.com/sebastian-software/ferromark/commit/5729e4aff2e9e290a6ae14f32b7d5ee18de111fd))
* add shared attributes and bracketed spans ([#473](https://github.com/sebastian-software/ferromark/issues/473)) ([99da2b2](https://github.com/sebastian-software/ferromark/commit/99da2b21f31ff60ca01219f62898f8403a95546f))
* **benchmarks:** add balanced campaigns and update TanStack ([9af95fc](https://github.com/sebastian-software/ferromark/commit/9af95fc3175bc7c2a199682ba3e6a1c276bfdad9))
* **benchmarks:** add manual Blacksmith runner profiles ([4fbfecb](https://github.com/sebastian-software/ferromark/commit/4fbfecbd955760b50fb92b1a6bb622708f4317bf))
* **benchmarks:** add manual macOS measurement and publication workflow ([50e8be2](https://github.com/sebastian-software/ferromark/commit/50e8be2aa16379de31bad4725b11c34d055db81d))
* **benchmarks:** add manual workflow, skill and Blacksmith runners ([5a0221e](https://github.com/sebastian-software/ferromark/commit/5a0221e987257adc494b6fc94f3289864e24a334))
* **benchmarks:** compare markdown-rs and micromark on the homepage ([add4421](https://github.com/sebastian-software/ferromark/commit/add442103b7b1f3ac296bc51b024b3b850710165))
* **benchmarks:** compare prominent Node Markdown processors ([4019c6a](https://github.com/sebastian-software/ferromark/commit/4019c6a8eaf2916de1038a3a83787782ecb1d721))
* **benchmarks:** complete missing comparison values ([581251f](https://github.com/sebastian-software/ferromark/commit/581251ffe551c8b6908e53927fe63662f4280818))
* **benchmarks:** complete the 22-row native and Node comparison ([290459f](https://github.com/sebastian-software/ferromark/commit/290459f0bda2e889227eca732cc31a1b325d8b47))
* **benchmarks:** complete the native and Node candidate matrix ([5f9c74d](https://github.com/sebastian-software/ferromark/commit/5f9c74d9aa9ec2096f68505d5c04368ae0d1810f))
* **benchmarks:** expand Markdown ecosystem comparisons ([97acfa1](https://github.com/sebastian-software/ferromark/commit/97acfa1590d96b313d46421be0878fca60a8c9d4))
* **benchmarks:** focus comparisons and score all inputs ([efa5d62](https://github.com/sebastian-software/ferromark/commit/efa5d6299dade617b676a913e7e450770a17a133))
* **benchmarks:** focus the main comparison and add TanStack Markdown ([256e961](https://github.com/sebastian-software/ferromark/commit/256e961b073391e32a5256378eb527e325d19f14))
* **benchmarks:** measure missing native and Linux ecosystem pairs ([2908019](https://github.com/sebastian-software/ferromark/commit/290801961e2433d29d5a32ddb78c8384a0fcd336))
* **benchmarks:** score every input and annotate output differences ([df4d85e](https://github.com/sebastian-software/ferromark/commit/df4d85ef45928dae3af87f435f0623072f5a63fe))
* **homepage:** link projects and publish expanded Node comparisons ([2cbca34](https://github.com/sebastian-software/ferromark/commit/2cbca34ed6f0f1d3e45a9dfd25b2399754055735))
* integrate Ferriki highlighting behind an optional feature ([f8ebc39](https://github.com/sebastian-software/ferromark/commit/f8ebc39a5f2d811dfd7299557808f4501adc829e))
* **npm:** ship the macOS addon for Apple Silicon only ([#470](https://github.com/sebastian-software/ferromark/issues/470)) ([8e1bff0](https://github.com/sebastian-software/ferromark/commit/8e1bff040a73f8902d63f4a03a0b2433efa7f7e2))
* **parser:** add blockquote attributions ([#476](https://github.com/sebastian-software/ferromark/issues/476)) ([4d0d598](https://github.com/sebastian-software/ferromark/commit/4d0d598ac02f4a4ac041af61e576a8d8fb6c8e95))
* **parser:** support opt-in ASCII guillemet digraphs ([#472](https://github.com/sebastian-software/ferromark/issues/472)) ([b69e457](https://github.com/sebastian-software/ferromark/commit/b69e457a9bcdfd721511df2af12f41abcd5dbec3))
* remove wiki link syntax ([#482](https://github.com/sebastian-software/ferromark/issues/482)) ([f608d7b](https://github.com/sebastian-software/ferromark/commit/f608d7b02d7882161b10b83e4b7c168d1fe7a9f5))


### Bug Fixes

* **benchmarks:** allow the full comparison to finish on Blacksmith ([4369379](https://github.com/sebastian-software/ferromark/commit/43693790c059093e048f34adaabe25454814945a))
* **benchmarks:** derive Bun metadata from the release version ([acd3bcf](https://github.com/sebastian-software/ferromark/commit/acd3bcfd2ebcbb6dcec67c7c0419b22df4c2c651))
* **benchmarks:** freeze current native dependencies for locked replay ([b58ef83](https://github.com/sebastian-software/ferromark/commit/b58ef83f202ba56ab7867dc10be88b70fc05cf79))
* **benchmarks:** pin the observed Blacksmith Mac CPU model ([78a43af](https://github.com/sebastian-software/ferromark/commit/78a43aff8fa2e14bb73e7b3408f8a1c12a5db7b0))
* **benchmarks:** verify host provenance and preserve interrupted archives ([aa5bc63](https://github.com/sebastian-software/ferromark/commit/aa5bc636ac72bc170d0331ba2bb1455d34a9305e))
* **ci:** retain commit history for benchmark evidence checks ([f914ad4](https://github.com/sebastian-software/ferromark/commit/f914ad4304c768b88c68ff99cf51e8a0bf88273f))
* clarify highlighted theme color trust boundary ([a880bd4](https://github.com/sebastian-software/ferromark/commit/a880bd4ca6151f62bd5ebb88fbfd6b6281128e3d))
* clarify theme color trust boundary and derive traits ([ed1a024](https://github.com/sebastian-software/ferromark/commit/ed1a0242be0d9949a90afbd34a6c7cc319385aac))
* **homepage:** annotate output differences beside library names ([5d36d25](https://github.com/sebastian-software/ferromark/commit/5d36d259906f53fad1980bb3ea678a0ecf73be27))
* **homepage:** restore implementation labels and align table padding ([0263c21](https://github.com/sebastian-software/ferromark/commit/0263c214325a6307bf9d40d4c1f5e4ca7bc608c0))
* **homepage:** update brace-expansion security override ([caa6a3b](https://github.com/sebastian-software/ferromark/commit/caa6a3b5838ea9382c44d2ccb0d93921dfe205a7))
* **homepage:** update brace-expansion security override ([0ae17b3](https://github.com/sebastian-software/ferromark/commit/0ae17b3a6d468165435d87237bed2ab373fd34be))
* **homepage:** verify canonical comparison platform labels ([be8ac73](https://github.com/sebastian-software/ferromark/commit/be8ac733b8ecc1fb795bd92c3641d01f524314ce))


### Performance Improvements

* **renderer:** keep abbreviation checks off the default render path ([#481](https://github.com/sebastian-software/ferromark/issues/481)) ([e2ba904](https://github.com/sebastian-software/ferromark/commit/e2ba904980212d916f45c0760e364d4f93286cdb))


### Documentation

* introduce Ferromark Flavored Markdown guide ([#479](https://github.com/sebastian-software/ferromark/issues/479)) ([f7c2c65](https://github.com/sebastian-software/ferromark/commit/f7c2c65ad31395bfa9c115e76bd84fb084fcb505))

## [2.4.0](https://github.com/sebastian-software/ferromark/compare/v2.3.0...v2.4.0) (2026-09-26)


### Features

* **renderer:** add metadata-preserving highlighted-line hook ([#458](https://github.com/sebastian-software/ferromark/issues/458)) ([8b6b517](https://github.com/sebastian-software/ferromark/commit/8b6b5174f71615bf91f8596dc3921fcb8ad70118))
* **transforms:** add typography, GitHub, and emoji passes ([#455](https://github.com/sebastian-software/ferromark/issues/455)) ([40913a3](https://github.com/sebastian-software/ferromark/commit/40913a34524b7b538145bbece112d3427a31ab29))

## [2.3.0](https://github.com/sebastian-software/ferromark/compare/v2.2.0...v2.3.0) (2026-09-26)


### Features

* **core:** expose read-only document outline ([#448](https://github.com/sebastian-software/ferromark/issues/448)) ([d8073f1](https://github.com/sebastian-software/ferromark/commit/d8073f1348e5c92aa7587c43c082d3b55baad465))
* **homepage:** adopt ferramenta-family landing kit ([#446](https://github.com/sebastian-software/ferromark/issues/446)) ([cc5a411](https://github.com/sebastian-software/ferromark/commit/cc5a41102a6d4987a047dfa60508d9e11536964d))
* **transforms:** add optional native pass pipeline ([#452](https://github.com/sebastian-software/ferromark/issues/452)) ([b3a6d26](https://github.com/sebastian-software/ferromark/commit/b3a6d26b117680784e6afd1b94a226284bbf87fe))
* **transforms:** add table of contents builder ([#453](https://github.com/sebastian-software/ferromark/issues/453)) ([9567487](https://github.com/sebastian-software/ferromark/commit/9567487be70078c10a243c644e59ee87f8673761))


### Bug Fixes

* **homepage:** use release package version ([#454](https://github.com/sebastian-software/ferromark/issues/454)) ([39531fc](https://github.com/sebastian-software/ferromark/commit/39531fc9d2bba09eccc3d2d87e89b78677417585))
* **renderer:** keep heading and footnote IDs unique ([#444](https://github.com/sebastian-software/ferromark/issues/444)) ([01acef0](https://github.com/sebastian-software/ferromark/commit/01acef0760bb5e940461c5a05c9c2e1d5abbf407))

## [2.2.0](https://github.com/sebastian-software/ferromark/compare/v2.1.2...v2.2.0) (2026-09-25)


### Features

* **node:** accept UTF-8 bytes as Markdown input ([#441](https://github.com/sebastian-software/ferromark/issues/441)) ([7371efe](https://github.com/sebastian-software/ferromark/commit/7371efef2e1393d1f3e50edbe712df5cfe481401))


### Performance Improvements

* **node:** convert input strings in one pass ([#437](https://github.com/sebastian-software/ferromark/issues/437)) ([88e5e31](https://github.com/sebastian-software/ferromark/commit/88e5e31cfbb972f9355effb05f430e5952c61edf))
* **node:** pass options to the addon in a compact form ([#439](https://github.com/sebastian-software/ferromark/issues/439)) ([2f283d4](https://github.com/sebastian-software/ferromark/commit/2f283d4e4e7398c9fad64cfc77e45f672eac0900))
* **node:** render one-shot calls without options on a kept per-thread renderer ([#440](https://github.com/sebastian-software/ferromark/issues/440)) ([241944e](https://github.com/sebastian-software/ferromark/commit/241944ea35c11046abec0f2608d6d1a6361b1b41))

## [2.1.2](https://github.com/sebastian-software/ferromark/compare/v2.1.1...v2.1.2) (2026-09-24)


### Performance Improvements

* **parser:** scan ByteClass stop bytes with SSSE3 and AVX2 on x86-64 ([#426](https://github.com/sebastian-software/ferromark/issues/426)) ([f8fff4c](https://github.com/sebastian-software/ferromark/commit/f8fff4c905efdd145bf3c5e1fe0544ae1108015e))
* **parser:** scan line ends with SSE2 on x86-64 ([#431](https://github.com/sebastian-software/ferromark/issues/431)) ([c6a29e3](https://github.com/sebastian-software/ferromark/commit/c6a29e34460038055ecf7744cace59b0b60e8e70))
* **renderer:** classify escape bytes with inlined SSE2 on x86-64 ([#430](https://github.com/sebastian-software/ferromark/issues/430)) ([dfcfe98](https://github.com/sebastian-software/ferromark/commit/dfcfe983435e3f1291fce75c49ead3ed99ac0723))

## [2.1.1](https://github.com/sebastian-software/ferromark/compare/v2.1.0...v2.1.1) (2026-09-23)


### Performance Improvements

* **renderer:** compare a raw HTML tag only with the filtered names sharing its initial ([#418](https://github.com/sebastian-software/ferromark/issues/418)) ([4b7b259](https://github.com/sebastian-software/ferromark/commit/4b7b25913ae0b82cf07ce056497460eb0391f503))
* **renderer:** plan heading ids in reusable claim storage ([#422](https://github.com/sebastian-software/ferromark/issues/422)) ([77b2fcd](https://github.com/sebastian-software/ferromark/commit/77b2fcd19fc7b649dfda3fe01825dcde113d131c))

## [2.1.0](https://github.com/sebastian-software/ferromark/compare/v2.0.1...v2.1.0) (2026-09-23)


### Features

* prefix emitted heading IDs ([#410](https://github.com/sebastian-software/ferromark/issues/410)) ([1667e19](https://github.com/sebastian-software/ferromark/commit/1667e199fd0a76aa48b4dca2ab09c59c81f5ef4c))
* support heading level offsets ([#409](https://github.com/sebastian-software/ferromark/issues/409)) ([aceafd3](https://github.com/sebastian-software/ferromark/commit/aceafd32a14d4c6d1b20b46ec3c2c5b0db69d34e))


### Bug Fixes

* ensure unique heading IDs ([#408](https://github.com/sebastian-software/ferromark/issues/408)) ([e890ccb](https://github.com/sebastian-software/ferromark/commit/e890ccbd85018d7af1876d4f9ae4d41a0deadada))
* **parser:** trim only ASCII whitespace at block boundaries ([#414](https://github.com/sebastian-software/ferromark/issues/414)) ([7eda5a4](https://github.com/sebastian-software/ferromark/commit/7eda5a4bb06c859c1045ba81f0c1178f9e88b065))


### Performance Improvements

* **node:** keep the reusable renderer's output buffer between calls ([#412](https://github.com/sebastian-software/ferromark/issues/412)) ([1a4b606](https://github.com/sebastian-software/ferromark/commit/1a4b60646d1cb36431855bc0429ea493ea5af795))
* **parser:** find NUL bytes and the first ]: in one root scan ([#413](https://github.com/sebastian-software/ferromark/issues/413)) ([c12698b](https://github.com/sebastian-software/ferromark/commit/c12698bddc10a6573b1e75f9a0eadb33967e90e4))
* **renderer:** gate the GFM tag filter on the first name byte ([#411](https://github.com/sebastian-software/ferromark/issues/411)) ([6833228](https://github.com/sebastian-software/ferromark/commit/6833228649b301b7e6f8c8c271c3259206a4f458))

## [2.0.1](https://github.com/sebastian-software/ferromark/compare/v2.0.0...v2.0.1) (2026-09-22)


### Bug Fixes

* **renderer:** remove renderer-owned inline TOC ([#397](https://github.com/sebastian-software/ferromark/issues/397)) ([716a5c6](https://github.com/sebastian-software/ferromark/commit/716a5c6d3ecc7fcc042065350cbd4409dc1aa720))

## [2.0.0](https://github.com/sebastian-software/ferromark/compare/v2.0.0-rc.2...v2.0.0) (2026-09-21)


### ⚠ BREAKING CHANGES

* **api:** `Renderer`, `RenderError`, `RenderResult`, `ast::Position`, `ParseErrorKind::{UnexpectedToken, InvalidSyntax, UnexpectedEof}`, `ParserOptions.gfm` and `HtmlRendererOptions.highlight` are removed; `ParseErrorKind` is `#[non_exhaustive]`; `HtmlRendererOptions::gfm()` is now the convenience profile and the strict profile is `gfm_spec()`; `HtmlRendererOptions.soft_break` takes effect. See docs/migration-v2.md.

### Features

* **homepage:** put ferromark in the header lockup and quiet the family switcher ([98f630a](https://github.com/sebastian-software/ferromark/commit/98f630ae11919a0686ca57c4a3704e0250daa3a5))
* **homepage:** put ferromark in the header lockup and quiet the family switcher ([779f72a](https://github.com/sebastian-software/ferromark/commit/779f72aaa423618c2e15b0dd53cdd805935dc093))
* **homepage:** serve the documentation from ferromark.dev ([dc3c58f](https://github.com/sebastian-software/ferromark/commit/dc3c58faf2bb7d58919dc7b9f5302e885931cafc))
* **homepage:** serve the documentation from ferromark.dev ([0cb0bf1](https://github.com/sebastian-software/ferromark/commit/0cb0bf143480333e6cfe50f6c73efd560bd49320))
* **homepage:** tell the story of what sets Ferromark apart and the guardrails behind it ([eeef0e8](https://github.com/sebastian-software/ferromark/commit/eeef0e8f62fee8080fabc0f3bbe1bab3fd05b09a))
* **homepage:** tell the story of what sets Ferromark apart and the guardrails behind it ([fc93726](https://github.com/sebastian-software/ferromark/commit/fc9372690a1462994801547cbe103b430edf89b9))


### Bug Fixes

* **benchmarks:** read the runtime-profile sources from the tree at the revision ([9ec4e8c](https://github.com/sebastian-software/ferromark/commit/9ec4e8c75332e226a0be0aaeaca6a207bae773c8))
* **benchmarks:** read the runtime-profile sources from the tree at the revision ([d013b5d](https://github.com/sebastian-software/ferromark/commit/d013b5d8e924ad24fcc0a42bc9d8b3bbaae4e599))
* **node:** harden libc detection and verify registry dist-tags ([#367](https://github.com/sebastian-software/ferromark/issues/367)) ([7740a5d](https://github.com/sebastian-software/ferromark/commit/7740a5d21ab39c82ce53628aad184489b48329ec)), closes [#359](https://github.com/sebastian-software/ferromark/issues/359) [#361](https://github.com/sebastian-software/ferromark/issues/361) [#362](https://github.com/sebastian-software/ferromark/issues/362)
* **parser:** bound emphasis nesting with max_nesting_depth ([#372](https://github.com/sebastian-software/ferromark/issues/372)) ([e8439fd](https://github.com/sebastian-software/ferromark/commit/e8439fd81757678e7cb4e811cb40835d7dfe899d)), closes [#371](https://github.com/sebastian-software/ferromark/issues/371)
* **parser:** bound inline bracket nesting with max_nesting_depth ([#369](https://github.com/sebastian-software/ferromark/issues/369)) ([2887b2b](https://github.com/sebastian-software/ferromark/commit/2887b2bd256263fd1a11b579cd1a148dc5a5c2e9)), closes [#349](https://github.com/sebastian-software/ferromark/issues/349)
* **parser:** follow the spec for tabs after list markers, type-1 HTML closers and MDX flow lines ([#382](https://github.com/sebastian-software/ferromark/issues/382)) ([e532dcf](https://github.com/sebastian-software/ferromark/commit/e532dcf49af114fa04de4cd03bd1d7607d1cf4bf))
* **parser:** keep laziness to open paragraphs and bound container and inline costs ([#383](https://github.com/sebastian-software/ferromark/issues/383)) ([8d957e3](https://github.com/sebastian-software/ferromark/commit/8d957e308df87f04e253578830ec994b40ae2bdf))
* **parser:** key the JSX closer memo without std::String ([c84743c](https://github.com/sebastian-software/ferromark/commit/c84743cb5bc5ec5a75c7fda71e5013eba9cfd2f6))
* **parser:** key the JSX closer memo without std::String ([85660dd](https://github.com/sebastian-software/ferromark/commit/85660dd547ab729334adf4ec4b054a90c2c171d0))
* **release:** hand npm publish local tarball paths ([5aa4384](https://github.com/sebastian-software/ferromark/commit/5aa43842bbea9a11342cc7974d5b0b596289d92d))
* **release:** hand npm publish local tarball paths ([3a3fa03](https://github.com/sebastian-software/ferromark/commit/3a3fa03a8ea1aa04950f34d07399ae1f0f267632))
* **renderer:** bound code annotation ranges and keep root-absolute links with an empty base ([#380](https://github.com/sebastian-software/ferromark/issues/380)) ([1037fb5](https://github.com/sebastian-software/ferromark/commit/1037fb5d78929f83ed2d814187150c732ded64ff))
* **renderer:** normalize base URL for Markdown links ([#376](https://github.com/sebastian-software/ferromark/issues/376)) ([012b1e4](https://github.com/sebastian-software/ferromark/commit/012b1e4d37828619bcb9bda1479bf5c720fb9008))


### Performance Improvements

* **allocator:** lower the fresh arena floor to 2 KB ([be8d611](https://github.com/sebastian-software/ferromark/commit/be8d611297d4113cefd8d66eb9752eb2589cd4af))
* **allocator:** size a fresh arena from the input instead of a 16 KB floor ([6befcd4](https://github.com/sebastian-software/ferromark/commit/6befcd41a218668d7b3825af67e7f09898acea5f))
* **parser:** answer the closer probe from a forward window, not a hash table ([2a46cf5](https://github.com/sebastian-software/ferromark/commit/2a46cf5e34d1b57c3f534a977c5a1f0db1e19d59))
* **parser:** answer the closer question from a forward window ([6505b93](https://github.com/sebastian-software/ferromark/commit/6505b939d7634be598e0bd12517d76d737ca050d))
* **parser:** count inline nesting in a plain cell on the parser ([ac793b2](https://github.com/sebastian-software/ferromark/commit/ac793b2560dc024f55f2c42dfb17736faf494ac6))
* **parser:** keep the inline nesting depth in a plain cell ([39b1f0b](https://github.com/sebastian-software/ferromark/commit/39b1f0b75ab46651f4428c6beafca0a96ba189bc))
* **parser:** make math, MDX and definition-list scans linear ([#384](https://github.com/sebastian-software/ferromark/issues/384)) ([bffc89f](https://github.com/sebastian-software/ferromark/commit/bffc89f6034776da19ed24e40b3eb5ac33e50452))
* **parser:** make nested link probing linear ([#374](https://github.com/sebastian-software/ferromark/issues/374)) ([ca82ec2](https://github.com/sebastian-software/ferromark/commit/ca82ec2f4ae4d6154c008cd92c2ea32a8e51c4dc)), closes [#350](https://github.com/sebastian-software/ferromark/issues/350)
* **parser:** memoize missing MDX JSX closers ([#377](https://github.com/sebastian-software/ferromark/issues/377)) ([e1b3489](https://github.com/sebastian-software/ferromark/commit/e1b34892fdfa15254a9445bce2f0c9f858438a14))
* **parser:** repair the release-head regression and state measured figures on the homepage and README ([fe8987c](https://github.com/sebastian-software/ferromark/commit/fe8987c410dd7d21964169548a9c2c3ed8725dc9))
* **parser:** run the laziness tracker on demand and allocate memo tables on first use ([60602a5](https://github.com/sebastian-software/ferromark/commit/60602a5a78babff67d47b1dcf799d3ea1ca415f2))


### Miscellaneous Chores

* **release:** finalize the stable 2.0.0 release ([#373](https://github.com/sebastian-software/ferromark/issues/373)) ([e0fe363](https://github.com/sebastian-software/ferromark/commit/e0fe363636c9e11444f634b5f10a1edce5854481)), closes [#363](https://github.com/sebastian-software/ferromark/issues/363) [#351](https://github.com/sebastian-software/ferromark/issues/351) [#352](https://github.com/sebastian-software/ferromark/issues/352)


### Code Refactoring

* **api:** freeze the public API for 2.0.0 ([#370](https://github.com/sebastian-software/ferromark/issues/370)) ([bdcbf87](https://github.com/sebastian-software/ferromark/commit/bdcbf871d983de8323506f5ce98c82b5cdf60a0c)), closes [#353](https://github.com/sebastian-software/ferromark/issues/353) [#354](https://github.com/sebastian-software/ferromark/issues/354) [#355](https://github.com/sebastian-software/ferromark/issues/355) [#356](https://github.com/sebastian-software/ferromark/issues/356) [#357](https://github.com/sebastian-software/ferromark/issues/357) [#358](https://github.com/sebastian-software/ferromark/issues/358)

## [2.0.0-rc.2](https://github.com/sebastian-software/ferromark/compare/v2.0.0-rc.1...v2.0.0-rc.2) (2026-09-16)


### ⚠ BREAKING CHANGES

* **renderer:** `HtmlRendererOptions::soft_break`, `hard_break`, `base_url`, `source_path` and `code_annotation_meta_key` are now `Cow<'static, str>`, and `autolink_patterns` is `Cow<'static, [Cow<'static, str>]>`. Assignments need `.into()`: `base_url: "/docs/".to_string()` becomes `base_url: "/docs/".into()`, and `autolink_patterns: vec!["mailto:".to_string()]` becomes `autolink_patterns: vec!["mailto:".into()].into()`. A `&'static str` borrows, a `String` moves in, and any other value must be owned first (`value.to_string().into()`). Reads are unaffected because the fields deref to `str`. See docs/migration-v2.md and docs/decisions/2026-09-15-borrowed-renderer-options.md.

### Features

* **node:** add a profile-guided training driver ([7c684bc](https://github.com/sebastian-software/ferromark/commit/7c684bc23235c4e35be83533537ba7c7e5da3845))


### Performance Improvements

* accelerate parsing and rendering on Apple Silicon (rounds 2 and 3) ([#323](https://github.com/sebastian-software/ferromark/issues/323)) ([71a051d](https://github.com/sebastian-software/ferromark/commit/71a051de4a26ef7b2ca62c7375991f48c3c09421))
* **parser:** drive the definition pre-pass from `]:` occurrences ([c8a118f](https://github.com/sebastian-software/ferromark/commit/c8a118f2f847c280f077eef3685c3e478d5e8887))
* **parser:** reuse the line the block dispatchers already scanned ([e3215b7](https://github.com/sebastian-software/ferromark/commit/e3215b7cd8196f45e88a187dac2162d1c079309d))
* **parser:** scan each list line once while walking items ([87556c3](https://github.com/sebastian-software/ferromark/commit/87556c31daebd35458109740fb7f1ce81a3591e4))
* **parser:** scan short inline slices without the vector search ([6e2442f](https://github.com/sebastian-software/ferromark/commit/6e2442fa424b56348d32cfd864f9e071948acd10))
* **parser:** step over the terminator each line walk already found ([7ff949b](https://github.com/sebastian-software/ferromark/commit/7ff949b25a9c535dc2641b94a7c68e6274833547))
* **parser:** trim the emphasis bookkeeping around pairing ([e2a3df7](https://github.com/sebastian-software/ferromark/commit/e2a3df7032abbf3d2e33b05899d5a43489b20275))
* **parser:** walk definition lists and table metadata line by line once ([72fcb46](https://github.com/sebastian-software/ferromark/commit/72fcb46e81ec70da3baed53b4c0da43b6c7e7de4))
* **renderer:** allocate heading scratch buffers on first use ([0958933](https://github.com/sebastian-software/ferromark/commit/095893390bd6bb6597b0fed794f6905fe7852de9))
* **renderer:** assemble plain fence markup from merged literals ([1dcf3ea](https://github.com/sebastian-software/ferromark/commit/1dcf3ea538c7d16856710e37edddb08f80f98ed1))
* **renderer:** borrow default renderer option strings ([62cdcd0](https://github.com/sebastian-software/ferromark/commit/62cdcd015b54abd770a4b056822282050b34441e))
* **renderer:** build the autolink first-byte index once per renderer ([ee662c5](https://github.com/sebastian-software/ferromark/commit/ee662c5eab01eb530ca80e4de44093b387edcf63))
* **renderer:** emit bare fence languages without the metadata tokenizer ([8059f0f](https://github.com/sebastian-software/ferromark/commit/8059f0fdb0adf0be5abba8eb627c0cf850c233f8))
* **renderer:** emit generated heading ids without escaping ([3ce3e43](https://github.com/sebastian-software/ferromark/commit/3ce3e432bdfd480951673aed0f4d18fbd2df284f))
* **renderer:** give short documents an output capacity floor ([bcc8ab1](https://github.com/sebastian-software/ferromark/commit/bcc8ab1396cd94106e4eac12dc6ff5260e00ff1a))
* **renderer:** keep the source-span attribute gate inline ([f1e6dcb](https://github.com/sebastian-software/ferromark/commit/f1e6dcb410321a943d38631da19cc0f8a1d93b25))
* **renderer:** reset only the footnote state the options can write ([33ef51b](https://github.com/sebastian-software/ferromark/commit/33ef51bb89ca8d1d0efcbd48cd4c77553ebc9bf4))
* **renderer:** resolve autolink patterns once per text node ([d3ec646](https://github.com/sebastian-software/ferromark/commit/d3ec646166b951a51fe41943be305e86804f1ec7))
* **renderer:** skip the setup scan when no option reads its result ([3819e0c](https://github.com/sebastian-software/ferromark/commit/3819e0cd9d0399fb2048b7e11a07b87bd5ea84b3))
* **renderer:** slugify single-text headings from the source ([fd69a21](https://github.com/sebastian-software/ferromark/commit/fd69a215b9f184db4e670186d5450cfa3b1b3bac))
* **renderer:** write ASCII slug bytes through a cursor ([6fef693](https://github.com/sebastian-software/ferromark/commit/6fef693f8efba87a63543e6dfd55a26fe84163ea))

## 2.0.0-rc.1

First release candidate for the new arena-allocated Markdown parser and HTML
renderer, based on the MIT-licensed OX-Content core. This is a breaking Rust API
change and a candidate for testing before the stable v2 release.

### Install

```sh
npm install ferromark@next
cargo add ferromark@=2.0.0-rc.1
```

For reproducible Node testing, install `ferromark@2.0.0-rc.1` explicitly.
The RC does not replace npm's stable `latest` tag.

The Rust distribution is a single `ferromark` crate with public allocator, AST,
parser and renderer modules. Node continues to install its native platform package.

### What to test

- Real documents through the Rust convenience functions or arena AST API.
- Node's rendering, reusable renderer, metadata extraction and highlighter APIs.
- Document-wide reference definitions and footnote scope, including containers.
- Optional marked text, inline notes, reference policy and CSS-addressable tables.

Read the [migration guide](https://github.com/sebastian-software/ferromark/blob/v2.0.0-rc.1/docs/migration-v2.md)
for removed options, changed defaults and the v2 API. The v1 CLI and MDX component
compiler APIs are not part of v2. MDX syntax capture does not execute JavaScript.

### Validation and known limits

The release requires the full platform CI, a verified Rust package build, and all
nine npm archives. Six native targets have runtime tests; the two musl targets
are built and inspected. Registry installations are checked before the GitHub
prerelease is created.

The measured structural reference-prepass overhead on two real documents is
tracked in [#320](https://github.com/sebastian-software/ferromark/issues/320) as a
follow-up optimization. The owner accepted it for this release. Performance
claims remain tied to the archived workloads, options and library pins.

Please include the input document, options, platform and version when reporting
RC issues. Upstream attribution and specification-fixture licenses are preserved.
