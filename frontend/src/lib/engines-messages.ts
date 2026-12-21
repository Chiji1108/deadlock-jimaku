import type { Locale } from "../generated/Locale";

const ja = {
  interim: "途中の字幕",
  interimHint: "話している間に出す字幕",
  interimScale: "正確さは、正しく書けた文字の割合です（録音 2 本）",
  free: "無料",
  google: "音声は Google に送られる",
  qwenLive: "Chrome を使わない。用語のヒントは渡せない",
  haas: "Haas-ja（ローカル）",
  haasLive:
    "日本語だけ。Chrome を使わず、音声は PC から出ない。話している間、PC の中で何度も認識し直すので、PC の負荷は上がる。初回に約 400 MB をダウンロードする。途中の字幕としての正確さは測っていない",
  whisper: "Whisper（ローカル）",
  whisperLive:
    "Chrome を使わず、音声は PC から出ない。ヒーローの名前を教えられ、日本語以外でも出せる。文字が進むのは約 0.5 秒おき（Haas-ja は約 0.3 秒おき）で、話している間の半分ほど GPU を使う。確定も Whisper ならそのモデル、ほかなら large-v3-turbo を使う（初回に約 600 MB をダウンロードする）",
  off: "出さない",
  final: "確定の文字起こし",
  finalHint: "話し終えたあとに置き換える字幕",
  finalScale:
    "正確さは、正しく書けた文字の割合です（録音 2 本）。速さは、話し終えてから文字が届くまで",
  chromeFinal: "発話の区切りも Chrome が決める。音声は Google に送られる",
  gptTime: "1.6〜2.3 秒",
  server: "Deadlock字幕のサーバー",
  betaFree: "ベータ期間中は無料",
  serverFinal: "サーバーが文字起こしのモデルを選びます。標準は Qwen Audio 3.1 ASR Flash です。",
  grokTime: "0.6〜1.0 秒",
  qwenTime: "1.3〜3.1 秒",
  maiTime: "0.8〜0.9 秒",
  mai: "ヒーローの名前を教えるので、カタカナの用語に強い",
  haasTime: "GPU で約 0.1 秒、CPU だけなら 1〜1.5 秒",
  haasFinal:
    "日本語だけ。音声は PC から出ない。用語を教えられないので、カタカナの用語は間違えやすい。初回に約 400 MB をダウンロードする。Intel の Mac では動かない",
  reazon: "ReazonSpeech k2（ローカル）",
  cpuTime: "CPU で約 0.1 秒",
  reazonFinal:
    "日本語だけ。音声は PC から出ない。辞書の用語を教えるので、カタカナの用語に強い（合成音声の 207 個のうち 185 個。Haas-ja は 177 個、Chrome は 171 個）。書き方の違い（「バイオレット」を「ヴァイオレット」）もあり、ふだんの言葉の正確さは Chrome より下。句読点は、話の間から付ける（Chrome と同じくらい）。GPU を使わない。初回に約 650 MB をダウンロードする",
  turbo: "Whisper large-v3-turbo（ローカル）",
  gpuThree: "GPU で約 0.3 秒",
  turboFinal:
    "音声は PC から出ない。ヒーローの名前を教えるので、Haas-ja よりカタカナの用語に強い。GPU を使う。初回に約 600 MB をダウンロードする。Intel の Mac では動かない",
  large: "Whisper large-v3（ローカル）",
  gpuFive: "GPU で約 0.5 秒",
  largeFinal:
    "turbo より用語に強く、約 2 倍遅い。初回に約 1.1 GB をダウンロードする。ほかは turbo と同じ",
  terms: "用語",
  termsHint:
    "ヒーロー・スキル・アイテムの判定。翻訳を GPT にしたときは、翻訳と同時に判定するので選びません",
  termsScale: "正確さは、63 文のテストで、用語を正しく判定できた割合です",
  dictionary: "辞書の一致（ローカル）",
  instant: "すぐ",
  exact: "正式な名前だけ。略称や「〇〇のウルト」は判定しない",
  nano: "Gemini Nano（Chrome の中）",
  nanoTime: "1 問 約 0.4 秒",
  nanoHint:
    "文字を PC から出さない。初回に Chrome が約 4 GB をダウンロードし、GPU のメモリ（VRAM）を約 3 GB 使う。使えない PC では辞書の一致になる",
  gemma: "Gemma 4 E4B（ローカル）",
  gpuOne: "GPU で約 0.1 秒",
  gemmaHint:
    "文字を PC から出さない。GPU のメモリを 5 GB 以上使う。初回に約 5 GB をダウンロードする。Intel の Mac では動かない",
  luna: "GPT-6 Luna（Decisions）",
  quarter: "約 0.25 秒",
  fifth: "約 0.2 秒",
  fourTenths: "約 0.4 秒",
  half: "約 0.5 秒",
  serverTerms: "サーバーが、そのときのおすすめのモデルで判定する",
  translation: "翻訳",
  translationHint:
    "訳文。GPT は用語も同時に判定します（訳文の名前を用語から作るので、1 回で聞きます）",
  translationScale:
    "正確さは、63 文のテストで、アプリが訳文から用語を出せた割合です（英語 / ロシア語）。料金は 1 言語あたり",
  serverTranslation: "サーバーが、そのときのおすすめのモデルで訳す",
  chromeTranslation: "Chrome の翻訳",
  chromeNote: "ロシア語では、用語の名前まで訳してしまう。ゲームの言い回しは苦手",
  sharedGemma:
    "文字を PC から出さない。GPU のメモリを 5 GB 以上使う（用語と同じものを使う）。初回に約 5 GB をダウンロードする。Intel の Mac では動かない",
  eightTenths: "約 0.8 秒",
  second: "約 1 秒",
  qwenNote:
    "汎用の AI に訳させる。回数の上限に当たりにくい。ロシア語では、用語の名前を訳すことがある",
  oneHalf: "約 1.5 秒",
  lunaNote: "汎用の AI に訳させる。用語は Hy-MT2 と同じくらい守るが、遅い",
  sevenTenths: "約 0.7 秒",
  gemmaNote:
    "汎用の AI に訳させる。用語は Hy-MT2 と同じくらい守り、回数の上限に当たりにくい。OpenRouter が、送った文を残さない会社だけに回す",
  terra: "GPT-6.1 Terra（用語も）",
  twoHalf: "約 2.5 秒",
  terraHint: "訳がいちばん自然。用語も同時に判定する（用語の正確さは 98%）",
  furigana: "ふりがな",
  readingHint: "日本語の漢字の読み",
  readingScale:
    "正確さは、読み分けの難しい 60 文のテストで、正しく読めた割合です（ふだんの文は、辞書だけでもほぼ読めます）",
  readings: "辞書（ローカル）",
  readingsHint: "文の意味で読みが変わる語（辛い、人気）は間違えることがある",
  serverReadings: "辞書 + Deadlock字幕のサーバー",
  serverReadingsHint: "読みが分かれる語を、辞書の候補からサーバーが選ぶ",
  decider: "辞書 + Perplexity Decider",
  deciderHint: "読みが分かれる語を、辞書の候補から選ぶ。まれに、合っていた読みを替えてしまう",
  terraReading: "辞書 + GPT-6.1 Terra",
  readingNote: "辞書の読みを、文に合わせて直す",
  lunaReading: "辞書 + GPT-6 Luna",
  oneTwo: "約 1.2 秒",
  monthly: (yen: string, usd: number) => `毎日 3 時間で月 約 ¥${yen}（$${usd}）`,
  recommended: "おすすめ",
  precision: "高精度",
  betaHint:
    "Chrome と、Deadlock字幕のサーバーを使って作ります。1 日の上限に届いても、Chrome の作り方で続きます",
  noRelay: "サーバーを使わない",
  chromeHint: "多くの字幕ソフトと同じく、Chrome の音声認識と翻訳だけで作ります",
  eightGb: "VRAM 8 GB 以上推奨",
  plusHint:
    "Chrome のモードに、Chrome 内蔵の AI の用語の判定を足します。略称や「〇〇のウルト」も拾います。初回に約 4 GB をダウンロードします",
  best: "最高精度",
  openaiKey: "OpenAI のキーが要る",
  bestHint:
    "途中の字幕は Chrome、確定の字幕・翻訳・ふりがなは OpenAI の GPT で作ります。いちばん正確ですが、確定の字幕が出るまで 1〜2 秒長くかかります",
  cloud: "クラウド",
  lowMemory: "使用メモリ最小",
  qwenKey: "Qwen のキーが要る",
  cloudHint:
    "Chrome を開かず、途中の字幕を Qwen で作ります（Qwen の API キーが要ります）。ほかは「おすすめ」と同じで、Deadlock字幕のサーバーに頼みます。音声を Google に送りません",
  local: "ローカル",
  privateMode: "外に送らない",
  twelveGb: "VRAM 12 GB 以上推奨",
  localHint:
    "Chrome を開かず、この PC の中の AI だけで作ります。VRAM を 6 GB 以上使います（ゲームと合わせて 12 GB 以上を推奨）。初回に約 6 GB をダウンロードします",
  enterKeys: "API キーを入れる",
  gpt: "GPT が判定",
  transcription: "文字起こし",
  hourly: (hourly: number) => `約 $${hourly}／時間`,
};

const en: typeof ja = {
  interim: "Interim captions",
  interimHint: "Text shown while you speak",
  interimScale: "Character accuracy on two Japanese recordings.",
  free: "Free",
  google: "Chrome sends audio to Google.",
  qwenLive: "No Chrome required. Doesn’t accept glossary hints.",
  haas: "Haas-ja (local)",
  haasLive:
    "Japanese only. Audio stays on your computer. Repeated recognition increases CPU load. Downloads about 400 MB on first use. Interim accuracy hasn’t been measured.",
  whisper: "Whisper (local)",
  whisperLive:
    "Multilingual recognition on this computer with hero name hints. Updates about every 0.5 seconds and uses the GPU about half the time during speech. Shares the final Whisper model if selected, otherwise downloads large-v3-turbo (about 600 MB).",
  off: "Off",
  final: "Final transcription",
  finalHint: "Replaces interim captions after each pause",
  finalScale:
    "Character accuracy on two Japanese recordings. Speed measures the delay after speech ends.",
  chromeFinal: "Chrome detects pauses and sends audio to Google.",
  gptTime: "1.6–2.3 s",
  server: "Deadlock Jimaku server",
  betaFree: "Free in beta",
  serverFinal: "The server chooses the speech model. The default is Qwen Audio 3.1 ASR Flash.",
  grokTime: "0.6–1.0 s",
  qwenTime: "1.3–3.1 s",
  maiTime: "0.8–0.9 s",
  mai: "Uses hero name hints to improve recognition of Japanese game terms.",
  haasTime: "≈0.1 s on GPU or 1–1.5 s on CPU",
  haasFinal:
    "Japanese only. Audio stays local. No glossary hints. Downloads about 400 MB on first use. Unavailable on Intel Macs.",
  reazon: "ReazonSpeech k2 (local)",
  cpuTime: "≈0.1 s on CPU",
  reazonFinal:
    "Japanese only. CPU-based recognition with glossary hints. In a synthetic test it identified 185 of 207 terms, compared with 177 for Haas-ja and 171 for Chrome. Everyday speech scored lower than Chrome. Adds punctuation at pauses. Audio stays local. Downloads about 650 MB.",
  turbo: "Whisper large-v3-turbo (local)",
  gpuThree: "≈0.3 s on GPU",
  turboFinal:
    "Multilingual recognition on this computer using hero hints and the GPU. Downloads about 600 MB. Unavailable on Intel Macs.",
  large: "Whisper large-v3 (local)",
  gpuFive: "≈0.5 s on GPU",
  largeFinal:
    "Better term recognition than Turbo. Takes about twice as long. Same requirements, with a 1.1 GB download.",
  terms: "Term recognition",
  termsHint:
    "Identify heroes, items and abilities. GPT-6.1 Terra handles this task during translation.",
  termsScale: "Percentage of terms correctly identified in 63 Japanese sentences.",
  dictionary: "Glossary matching (local)",
  instant: "Instant",
  exact: "Matches full names. Doesn’t infer abbreviations or phrases such as “her ult”.",
  nano: "Gemini Nano (Chrome)",
  nanoTime: "≈0.4 s per decision",
  nanoHint:
    "Stays on this computer. Chrome downloads about 4 GB and uses about 3 GB of VRAM. Falls back to exact matches when unavailable.",
  gemma: "Gemma 4 E4B (local)",
  gpuOne: "≈0.1 s on GPU",
  gemmaHint:
    "Text stays on this computer. Requires at least 5 GB of GPU memory and a 5 GB download. Unavailable on Intel Macs.",
  luna: "GPT-6 Luna (Decisions)",
  quarter: "≈0.25 s",
  fifth: "≈0.2 s",
  fourTenths: "≈0.4 s",
  half: "≈0.5 s",
  serverTerms: "The server chooses the model for term recognition.",
  translation: "Translation",
  translationHint:
    "Translate final captions. GPT-6.1 Terra also identifies terms in the same request.",
  translationScale:
    "Term retention in 63 Japanese sentences translated into English and Russian, respectively. Cost is per target language.",
  serverTranslation: "The server chooses the translation model.",
  chromeTranslation: "Chrome translation",
  chromeNote: "Game slang can be inaccurate. Russian translations may translate names literally.",
  sharedGemma:
    "Text stays local. Requires at least 5 GB of GPU memory and a 5 GB download, shared with term recognition. Unavailable on Intel Macs.",
  eightTenths: "≈0.8 s",
  second: "≈1 s",
  qwenNote:
    "General-purpose model with higher rate limits. May translate terms literally in Russian.",
  oneHalf: "≈1.5 s",
  lunaNote: "Preserves terms about as well as Hy-MT2, with longer delays.",
  sevenTenths: "≈0.7 s",
  gemmaNote:
    "Similar term retention to Hy-MT2 with higher rate limits. OpenRouter selects providers that don’t retain your text.",
  terra: "GPT-6.1 Terra + terms",
  twoHalf: "≈2.5 s",
  terraHint:
    "Natural translations with term recognition in the same request. Identified 98% of terms in our Japanese test.",
  furigana: "Furigana",
  readingHint: "Pronunciation guides above Japanese kanji",
  readingScale:
    "Accuracy on 60 Japanese sentences with ambiguous readings. The dictionary handles most everyday sentences.",
  readings: "Dictionary (local)",
  readingsHint: "May miss context-dependent kanji readings.",
  serverReadings: "Dictionary + Deadlock Jimaku server",
  serverReadingsHint:
    "The server picks a reading from dictionary candidates when there are multiple possibilities.",
  decider: "Dictionary + Perplexity Decider",
  deciderHint:
    "Selects from the dictionary’s candidate readings. May occasionally change a correct reading.",
  terraReading: "Dictionary + GPT-6.1 Terra",
  readingNote: "Corrects dictionary readings using sentence context.",
  lunaReading: "Dictionary + GPT-6 Luna",
  oneTwo: "≈1.2 s",
  monthly: (_yen, usd) => `≈$${usd}/month at 3 hours/day`,
  recommended: "Recommended",
  precision: "Enhanced recognition",
  betaHint:
    "Chrome shows interim captions. The Deadlock Jimaku server handles final captions. Chrome takes over when you reach the daily limit.",
  noRelay: "No Jimaku server",
  chromeHint: "Google recognizes your voice through Chrome. Chrome translates on this computer.",
  eightGb: "8 GB VRAM recommended",
  plusHint:
    "Adds Chrome’s built-in AI for Japanese shorthand and ability names. Downloads about 4 GB on first use.",
  best: "GPT",
  openaiKey: "OpenAI key required",
  bestHint:
    "Chrome shows interim captions. OpenAI handles final transcription, translation and Japanese furigana. Final captions can take an extra 1–2 seconds.",
  cloud: "Cloud",
  lowMemory: "Low memory use",
  qwenKey: "Qwen key required",
  cloudHint:
    "Your Qwen key powers interim captions. The Jimaku beta service handles the other steps. No Chrome window or audio sent to Google.",
  local: "Local",
  privateMode: "On-device",
  twelveGb: "12 GB VRAM recommended",
  localHint:
    "Runs on this computer without Chrome. The full setup uses at least 6 GB of GPU memory. We recommend 12 GB with the game running. Downloads up to about 6 GB on first use.",
  enterKeys: "Add API keys",
  gpt: "GPT",
  transcription: "Speech recognition",
  hourly: (hourly) => `About $${hourly}/hr`,
};

export const engines = { ja, en } satisfies Record<Locale, typeof ja>;
