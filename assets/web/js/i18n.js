const I18N = (() => {
  const LANGS = [
    ['en', 'English'],
    ['id', 'Bahasa Indonesia'],
    ['zh-CN', '简体中文'],
    ['zh-TW', '繁體中文'],
    ['pt-BR', 'Português (Brasil)'],
    ['ja', '日本語'],
    ['ko', '한국어'],
  ];

  const DICT = {
    id: {
      'Today Gmail': 'Today Gmail',
      'Mail panel': 'Panel surel',
      Mail: 'Surel', Account: 'Akun', Docs: 'Dokumentasi', Logs: 'Log', Settings: 'Pengaturan',
 'Connect Gmail account': 'Hubungkan akun Gmail', 'Connect Gmail': 'Hubungkan Gmail', 'Disconnect Gmail': 'Putuskan Gmail', 'Confirm disconnect': 'Yakin putuskan', 'Open': 'Buka', 'Connected': 'Terhubung', 'Open this link and sign in with the Google account to connect:': 'Buka link ini dan masuk dengan akun Google yang mau dihubungkan:', 'Waiting for the sign in to finish': 'Menunggu proses masuk selesai', 'Start a Gmail OAuth link, open it, sign in, and the panel polls the result automatically.': 'Bikin link OAuth Gmail, buka, masuk, dan panel otomatis cek hasilnya.', 'The Gmail connection was removed': 'Koneksi Gmail sudah dilepas', 'Remove this Gmail from the Today account?': 'Hapus Gmail ini dari akun Today?',
 'Direct': 'Langsung', 'Accounts': 'Akun Gmail', 'Loading': 'Memuat', 'Gmail slots used': 'slot Gmail dipakai', 'Press List Gmail accounts': 'Tekan List Gmail accounts dulu', 'List Gmail straight from the Today connector api, no model prompt': 'List Gmail langsung dari connector api Today, tanpa prompt model', 'The answer comes straight from the connector endpoint, so it is instant and never invented.': 'Jawaban datang langsung dari connector endpoint, jadi instan dan tidak pernah dikarang.',
      'Search and read Gmail through the connected Today account': 'Cari dan baca Gmail lewat akun Today yang terhubung',
      'Connect the one Today account used for Gmail': 'Hubungkan satu akun Today yang dipakai untuk Gmail',
      'REST endpoints with runnable examples': 'Endpoint REST dengan contoh yang bisa dijalankan',
      'Recent panel and API activity': 'Aktivitas panel dan API terbaru',
      'Appearance, session and runtime': 'Tampilan, sesi dan runtime',
      Refresh: 'Muat ulang', Clear: 'Hapus', Search: 'Cari', Cancel: 'Batal', Close: 'Tutup',
      Copy: 'Salin', Copied: 'Tersalin', Done: 'Selesai', Verify: 'Verifikasi', Loading: 'Memuat',
      'Send code': 'Kirim kode', 'Send again': 'Kirim lagi', Disconnect: 'Putuskan',
      'Could not load': 'Gagal memuat', 'Try again': 'Coba lagi', Run: 'Jalankan', Running: 'Berjalan',
      Session: 'Sesi', Connected: 'Terhubung', 'Not connected yet': 'Belum terhubung',
      'Connected account': 'Akun terhubung', Tunnel: 'Tunnel',
      'Connect Today account': 'Hubungkan akun Today',
      'Disconnect the saved Today session?': 'Putuskan sesi Today yang tersimpan?',
      'Today session removed': 'Sesi Today dihapus',
      'OTP is sent by Today': 'OTP dikirim oleh Today',
      'Code from the email': 'Kode dari surel',
      'That email looks incomplete': 'Surel itu tampak belum lengkap',
      'Paste the code first': 'Tempel kodenya dulu',
      'Enter the code from the email': 'Masukkan kode dari surel',
      'One Today account only. The session cookie is stored on the server.': 'Satu akun Today saja. Cookie sesi disimpan di server.',
      'Connect Gmail inside the Today app for the same account. This panel only signs in to Today and saves the session cookie.':
        'Hubungkan Gmail di aplikasi Today untuk akun yang sama. Panel ini hanya masuk ke Today dan menyimpan cookie sesi.',
      Model: 'Model', 'Active model': 'Model aktif', From: 'Dari', To: 'Ke', Subject: 'Subjek',
      Limit: 'Batas', Date: 'Tanggal', Attachments: 'Lampiran', Body: 'Isi', Truncated: 'Terpotong',
      full: 'lengkap', 'No emails found': 'Tidak ada email ditemukan', 'Select an email': 'Pilih satu email',
      Messages: 'Pesan', 'Filter by sender': 'Filter pengirim', 'Filter by recipient': 'Filter penerima',
      'Subject contains': 'Subjek mengandung',
      'How Today Gmail works': 'Cara kerja Today Gmail',
      'This admin panel': 'Panel admin ini',
      'Send a Today email login code': 'Kirim kode login surel Today',
      'Verify the code and save the single account session': 'Verifikasi kode dan simpan sesi satu akun',
      'List Gmail metadata with a JSON prompt': 'Daftar metadata Gmail dengan prompt JSON',
      'Fetch the full body of exactly one email': 'Ambil isi lengkap tepat satu email',
      'Recent request log entries': 'Entri log permintaan terbaru',
      'Read the active config and tunnel state': 'Baca konfigurasi aktif dan status tunnel',
      'Request JSON': 'JSON permintaan', 'live response': 'respons langsung',
      'Session status': 'Status sesi', 'List emails': 'Daftar email', 'Get one full email': 'Ambil satu email penuh',
      'Shows whether one Today account is connected and the active tunnel link.': 'Menunjukkan apakah satu akun Today terhubung dan tautan tunnel aktif.',
      'Returns metadata only. Filters are optional. limit is clamped to 25.': 'Hanya metadata. Filter opsional. limit dibatasi sampai 25.',
      'One email per call. Use an id from list, or pass from, to, subject and date directly.': 'Satu email per panggilan. Gunakan id dari daftar, atau kirim from, to, subject dan date langsung.',
      'Request log': 'Log permintaan', time: 'waktu', method: 'metode', path: 'jalur', status: 'status',
      'No logs yet': 'Belum ada log', 'Nothing yet': 'Belum ada apa pun', 'Reading the last calls': 'Membaca panggilan terakhir',
      General: 'Umum', Appearance: 'Tampilan', Language: 'Bahasa', Light: 'Terang', Dark: 'Gelap',
      'Interface theme': 'Tema antarmuka',
      'Select the display theme of the application.': 'Pilih tema tampilan aplikasi.',
      'Interface language. Applies right away.': 'Bahasa antarmuka. Langsung diterapkan.',
      Version: 'Versi', Origin: 'Origin', 'Requests stay on the same origin': 'Permintaan tetap di origin yang sama',
      'Public link': 'Tautan publik', 'A cloudflare tunnel is live.': 'Tunnel cloudflare sedang aktif.',
      'Runtime config': 'Konfigurasi runtime',
      About: 'Tentang', 'Today build': 'Build Today', 'Today version': 'Versi Today',
      'Reconnect account': 'Sambungkan ulang akun', 'Tunnel link copied': 'Tautan tunnel tersalin',
      'API key required': 'API key diperlukan',
      'Enter the api_key from config.json to unlock this panel.': 'Masukkan api_key dari config.json untuk membuka panel ini.',
      'API key': 'API key',
      'Paste your api_key': 'Tempel api_key kamu',
      'Show key': 'Tampilkan kunci',
      'Hide key': 'Sembunyikan kunci',
      Unlock: 'Buka',
      'Stored only in this browser. Read it from config.json.': 'Hanya disimpan di browser ini. Ambil dari config.json.',
      'API key is required': 'API key wajib diisi',
      'Connected Gmail account': 'Akun Gmail terhubung',
      'Connect Gmail to generate a sign in link.': 'Hubungkan Gmail untuk membuat tautan masuk.',
      'No Gmail accounts connected': 'Belum ada akun Gmail terhubung',
    },
    'zh-CN': {
      'Today Gmail': 'Today Gmail',
      'Mail panel': '邮件面板',
      Mail: '邮件', Account: '账号', Docs: '文档', Logs: '日志', Settings: '设置',
 'Connect Gmail account': '连接 Gmail 账号', 'Connect Gmail': '连接 Gmail', 'Disconnect Gmail': '断开 Gmail', 'Confirm disconnect': '确认断开', 'Open': '打开', 'Connected': '已连接', 'Open this link and sign in with the Google account to connect:': '打开此链接并用要连接的 Google 账号登录：', 'Waiting for the sign in to finish': '等待登录完成', 'Start a Gmail OAuth link, open it, sign in, and the panel polls the result automatically.': '生成 Gmail OAuth 链接，打开并登录，面板会自动轮询结果。', 'The Gmail connection was removed': 'Gmail 连接已移除', 'Remove this Gmail from the Today account?': '从 Today 账号移除此 Gmail？',
 'Direct': '直连', 'Accounts': 'Gmail 账号', 'Loading': '加载中', 'Gmail slots used': '个 Gmail 名额已用', 'Press List Gmail accounts': '先点击 List Gmail accounts', 'List Gmail straight from the Today connector api, no model prompt': '直接通过 Today connector api 列出 Gmail，不使用模型提示', 'The answer comes straight from the connector endpoint, so it is instant and never invented.': '答案直接来自 connector 端点，即时返回且绝不编造。',
      'Search and read Gmail through the connected Today account': '通过已连接的 Today 账号搜索和阅读 Gmail',
      'Connect the one Today account used for Gmail': '连接用于 Gmail 的那一个 Today 账号',
      'REST endpoints with runnable examples': '带可运行示例的 REST 接口',
      'Recent panel and API activity': '面板与 API 的近期活动',
      'Appearance, session and runtime': '外观、会话与运行时',
      Refresh: '刷新', Clear: '清空', Search: '搜索', Cancel: '取消', Close: '关闭',
      Copy: '复制', Copied: '已复制', Done: '完成', Verify: '验证', Loading: '加载中',
      'Send code': '发送验证码', 'Send again': '重新发送', Disconnect: '断开连接',
      'Could not load': '加载失败', 'Try again': '重试', Run: '运行', Running: '运行中',
      Session: '会话', Connected: '已连接', 'Not connected yet': '尚未连接',
      'Connected account': '已连接账号', Tunnel: '隧道',
      'Connect Today account': '连接 Today 账号',
      'Disconnect the saved Today session?': '断开已保存的 Today 会话？',
      'Today session removed': 'Today 会话已移除',
      'OTP is sent by Today': 'OTP 由 Today 发送',
      'Code from the email': '邮件中的验证码',
      'That email looks incomplete': '邮箱地址似乎不完整',
      'Paste the code first': '请先粘贴验证码',
      'Enter the code from the email': '输入邮件中的验证码',
      'One Today account only. The session cookie is stored on the server.': '仅支持一个 Today 账号。会话 cookie 保存在服务器上。',
      'Connect Gmail inside the Today app for the same account. This panel only signs in to Today and saves the session cookie.':
        '在 Today 应用中为同一账号连接 Gmail。此面板只登录 Today 并保存会话 cookie。',
      Model: '模型', 'Active model': '当前模型', From: '发件人', To: '收件人', Subject: '主题',
      Limit: '数量', Date: '日期', Attachments: '附件', Body: '正文', Truncated: '已截断',
      full: '完整', 'No emails found': '未找到邮件', 'Select an email': '选择一封邮件',
      Messages: '邮件', 'Filter by sender': '按发件人筛选', 'Filter by recipient': '按收件人筛选',
      'Subject contains': '主题包含',
      'How Today Gmail works': 'Today Gmail 的工作方式',
      'This admin panel': '本管理面板',
      'Send a Today email login code': '发送 Today 邮箱登录验证码',
      'Verify the code and save the single account session': '验证验证码并保存单账号会话',
      'List Gmail metadata with a JSON prompt': '用 JSON 提示列出 Gmail 元数据',
      'Fetch the full body of exactly one email': '获取恰好一封邮件的完整正文',
      'Recent request log entries': '最近的请求日志条目',
      'Read the active config and tunnel state': '读取当前配置与隧道状态',
      'Request JSON': '请求 JSON', 'live response': '实时响应',
      'Session status': '会话状态', 'List emails': '列出邮件', 'Get one full email': '获取一封完整邮件',
      'Shows whether one Today account is connected and the active tunnel link.': '显示是否已连接一个 Today 账号以及有效的隧道链接。',
      'Returns metadata only. Filters are optional. limit is clamped to 25.': '仅返回元数据。筛选可选。limit 上限为 25。',
      'One email per call. Use an id from list, or pass from, to, subject and date directly.': '每次调用一封邮件。使用列表返回的 id，或直接传 from、to、subject 和 date。',
      'Request log': '请求日志', time: '时间', method: '方法', path: '路径', status: '状态',
      'No logs yet': '还没有日志', 'Nothing yet': '暂无内容', 'Reading the last calls': '正在读取最近的调用',
      General: '通用', Appearance: '外观', Language: '语言', Light: '浅色', Dark: '深色',
      'Interface theme': '界面主题',
      'Select the display theme of the application.': '选择应用程序的显示主题。',
      'Interface language. Applies right away.': '界面语言，立即生效。',
      Version: '版本', Origin: '来源', 'Requests stay on the same origin': '请求保持同源',
      'Public link': '公开链接', 'A cloudflare tunnel is live.': 'cloudflare 隧道正在运行。',
      'Runtime config': '运行时配置',
      About: '关于', 'Today build': 'Today 构建', 'Today version': 'Today 版本',
      'Reconnect account': '重新连接账号', 'Tunnel link copied': '隧道链接已复制',
      'API key required': '需要 API 密钥',
      'Enter the api_key from config.json to unlock this panel.': '输入 config.json 中的 api_key 以解锁此面板。',
      'API key': 'API 密钥',
      'Paste your api_key': '粘贴你的 api_key',
      'Show key': '显示密钥',
      'Hide key': '隐藏密钥',
      Unlock: '解锁',
      'Stored only in this browser. Read it from config.json.': '仅保存在此浏览器中。可从 config.json 查看。',
      'API key is required': '必须填写 API 密钥',
      'Connected Gmail account': '已连接的 Gmail 账号',
      'Connect Gmail to generate a sign in link.': '连接 Gmail 以生成登录链接。',
      'No Gmail accounts connected': '尚未连接 Gmail 账号',
    },
    'zh-TW': {
      'Today Gmail': 'Today Gmail',
      'Mail panel': '郵件面板',
      Mail: '郵件', Account: '帳號', Docs: '文件', Logs: '日誌', Settings: '設定',
 'Connect Gmail account': '連結 Gmail 帳號', 'Connect Gmail': '連結 Gmail', 'Disconnect Gmail': '中斷 Gmail', 'Confirm disconnect': '確認中斷', 'Open': '開啟', 'Connected': '已連結', 'Open this link and sign in with the Google account to connect:': '開啟此連結並用要連結的 Google 帳號登入：', 'Waiting for the sign in to finish': '等待登入完成', 'Start a Gmail OAuth link, open it, sign in, and the panel polls the result automatically.': '產生 Gmail OAuth 連結，開啟並登入，面板會自動輪詢結果。', 'The Gmail connection was removed': 'Gmail 連結已移除', 'Remove this Gmail from the Today account?': '從 Today 帳號移除此 Gmail？',
 'Direct': '直連', 'Accounts': 'Gmail 帳號', 'Loading': '載入中', 'Gmail slots used': '個 Gmail 名額已用', 'Press List Gmail accounts': '先按 List Gmail accounts', 'List Gmail straight from the Today connector api, no model prompt': '直接透過 Today connector api 列出 Gmail，不使用模型提示', 'The answer comes straight from the connector endpoint, so it is instant and never invented.': '答案直接來自 connector 端點，即時回傳且絕不編造。',
      'Search and read Gmail through the connected Today account': '透過已連線的 Today 帳號搜尋與閱讀 Gmail',
      'Connect the one Today account used for Gmail': '連線用於 Gmail 的那一個 Today 帳號',
      'REST endpoints with runnable examples': '附可執行範例的 REST 端點',
      'Recent panel and API activity': '面板與 API 的近期活動',
      'Appearance, session and runtime': '外觀、工作階段與執行環境',
      Refresh: '重新整理', Clear: '清空', Search: '搜尋', Cancel: '取消', Close: '關閉',
      Copy: '複製', Copied: '已複製', Done: '完成', Verify: '驗證', Loading: '載入中',
      'Send code': '傳送驗證碼', 'Send again': '重新傳送', Disconnect: '中斷連線',
      'Could not load': '載入失敗', 'Try again': '重試', Run: '執行', Running: '執行中',
      Session: '工作階段', Connected: '已連線', 'Not connected yet': '尚未連線',
      'Connected account': '已連線帳號', Tunnel: '通道',
      'Connect Today account': '連線 Today 帳號',
      'Disconnect the saved Today session?': '中斷已儲存的 Today 工作階段？',
      'Today session removed': 'Today 工作階段已移除',
      'OTP is sent by Today': 'OTP 由 Today 傳送',
      'Code from the email': '郵件中的驗證碼',
      'That email looks incomplete': '電子郵件地址似乎不完整',
      'Paste the code first': '請先貼上驗證碼',
      'Enter the code from the email': '輸入郵件中的驗證碼',
      'One Today account only. The session cookie is stored on the server.': '僅支援一個 Today 帳號。工作階段 cookie 儲存在伺服器上。',
      'Connect Gmail inside the Today app for the same account. This panel only signs in to Today and saves the session cookie.':
        '在 Today 應用程式中為同一帳號連結 Gmail。此面板只登入 Today 並儲存工作階段 cookie。',
      Model: '模型', 'Active model': '目前模型', From: '寄件人', To: '收件人', Subject: '主旨',
      Limit: '數量', Date: '日期', Attachments: '附件', Body: '內文', Truncated: '已截斷',
      full: '完整', 'No emails found': '找不到郵件', 'Select an email': '選擇一封郵件',
      Messages: '郵件', 'Filter by sender': '依寄件人篩選', 'Filter by recipient': '依收件人篩選',
      'Subject contains': '主旨包含',
      'How Today Gmail works': 'Today Gmail 的運作方式',
      'This admin panel': '本管理面板',
      'Send a Today email login code': '傳送 Today 郵箱登入驗證碼',
      'Verify the code and save the single account session': '驗證驗證碼並儲存單一帳號工作階段',
      'List Gmail metadata with a JSON prompt': '以 JSON 提示列出 Gmail 中繼資料',
      'Fetch the full body of exactly one email': '取得恰好一封郵件的完整內文',
      'Recent request log entries': '最近的請求日誌項目',
      'Read the active config and tunnel state': '讀取目前設定與通道狀態',
      'Request JSON': '請求 JSON', 'live response': '即時回應',
      'Session status': '工作階段狀態', 'List emails': '列出郵件', 'Get one full email': '取得一封完整郵件',
      'Shows whether one Today account is connected and the active tunnel link.': '顯示是否已連線一個 Today 帳號以及有效的通道連結。',
      'Returns metadata only. Filters are optional. limit is clamped to 25.': '僅回傳中繼資料。篩選為選填。limit 上限為 25。',
      'One email per call. Use an id from list, or pass from, to, subject and date directly.': '每次呼叫一封郵件。使用列表回傳的 id，或直接傳 from、to、subject 與 date。',
      'Request log': '請求日誌', time: '時間', method: '方法', path: '路徑', status: '狀態',
      'No logs yet': '還沒有日誌', 'Nothing yet': '暫無內容', 'Reading the last calls': '正在讀取最近的呼叫',
      General: '一般', Appearance: '外觀', Language: '語言', Light: '淺色', Dark: '深色',
      'Interface theme': '介面主題',
      'Select the display theme of the application.': '選擇應用程式的顯示主題。',
      'Interface language. Applies right away.': '介面語言，立即生效。',
      Version: '版本', Origin: '來源', 'Requests stay on the same origin': '請求維持同源',
      'Public link': '公開連結', 'A cloudflare tunnel is live.': 'cloudflare 通道正在執行。',
      'Runtime config': '執行環境設定',
      About: '關於', 'Today build': 'Today 构建', 'Today version': 'Today 版本',
      'Reconnect account': '重新連線帳號', 'Tunnel link copied': '通道連結已複製',
      'API key required': '需要 API 金鑰',
      'Enter the api_key from config.json to unlock this panel.': '輸入 config.json 中的 api_key 以解鎖此面板。',
      'API key': 'API 金鑰',
      'Paste your api_key': '貼上你的 api_key',
      'Show key': '顯示金鑰',
      'Hide key': '隱藏金鑰',
      Unlock: '解鎖',
      'Stored only in this browser. Read it from config.json.': '僅儲存在此瀏覽器中。可從 config.json 查看。',
      'API key is required': '必須填寫 API 金鑰',
      'Connected Gmail account': '已連接的 Gmail 帳號',
      'Connect Gmail to generate a sign in link.': '連接 Gmail 以產生登入連結。',
      'No Gmail accounts connected': '尚未連接 Gmail 帳號',
    },
    'pt-BR': {
      'Today Gmail': 'Today Gmail',
      'Mail panel': 'Painel de e-mails',
      Mail: 'E-mails', Account: 'Conta', Docs: 'Documentação', Logs: 'Registros', Settings: 'Configurações',
 'Connect Gmail account': 'Conectar conta Gmail', 'Connect Gmail': 'Conectar Gmail', 'Disconnect Gmail': 'Desconectar Gmail', 'Confirm disconnect': 'Confirmar desconexão', 'Open': 'Abrir', 'Connected': 'Conectado', 'Open this link and sign in with the Google account to connect:': 'Abra este link e entre com a conta Google para conectar:', 'Waiting for the sign in to finish': 'Aguardando o fim do login', 'Start a Gmail OAuth link, open it, sign in, and the panel polls the result automatically.': 'Gera um link OAuth do Gmail, abra, entre, e o painel consulta o resultado automaticamente.', 'The Gmail connection was removed': 'A conexão Gmail foi removida', 'Remove this Gmail from the Today account?': 'Remover este Gmail da conta Today?',
 'Direct': 'Direto', 'Accounts': 'Contas Gmail', 'Loading': 'Carregando', 'Gmail slots used': 'vagas Gmail usadas', 'Press List Gmail accounts': 'Pressione List Gmail accounts primeiro', 'List Gmail straight from the Today connector api, no model prompt': 'Lista Gmail direto da connector api do Today, sem prompt de modelo', 'The answer comes straight from the connector endpoint, so it is instant and never invented.': 'A resposta vem direto do connector endpoint, instantânea e nunca inventada.',
      'Search and read Gmail through the connected Today account': 'Pesquise e leia o Gmail pela conta Today conectada',
      'Connect the one Today account used for Gmail': 'Conecte a única conta Today usada para o Gmail',
      'REST endpoints with runnable examples': 'Endpoints REST com exemplos executáveis',
      'Recent panel and API activity': 'Atividade recente do painel e da API',
      'Appearance, session and runtime': 'Aparência, sessão e runtime',
      Refresh: 'Atualizar', Clear: 'Limpar', Search: 'Pesquisar', Cancel: 'Cancelar', Close: 'Fechar',
      Copy: 'Copiar', Copied: 'Copiado', Done: 'Pronto', Verify: 'Verificar', Loading: 'Carregando',
      'Send code': 'Enviar código', 'Send again': 'Enviar de novo', Disconnect: 'Desconectar',
      'Could not load': 'Não foi possível carregar', 'Try again': 'Tentar de novo', Run: 'Executar', Running: 'Executando',
      Session: 'Sessão', Connected: 'Conectado', 'Not connected yet': 'Ainda não conectado',
      'Connected account': 'Conta conectada', Tunnel: 'Túnel',
      'Connect Today account': 'Conectar conta Today',
      'Disconnect the saved Today session?': 'Desconectar a sessão Today salva?',
      'Today session removed': 'Sessão Today removida',
      'OTP is sent by Today': 'O OTP é enviado pelo Today',
      'Code from the email': 'Código do e-mail',
      'That email looks incomplete': 'Esse e-mail parece incompleto',
      'Paste the code first': 'Cole o código primeiro',
      'Enter the code from the email': 'Digite o código do e-mail',
      'One Today account only. The session cookie is stored on the server.': 'Apenas uma conta Today. O cookie de sessão fica no servidor.',
      'Connect Gmail inside the Today app for the same account. This panel only signs in to Today and saves the session cookie.':
        'Conecte o Gmail no aplicativo Today para a mesma conta. Este painel só entra no Today e salva o cookie de sessão.',
      Model: 'Modelo', 'Active model': 'Modelo ativo', From: 'De', To: 'Para', Subject: 'Assunto',
      Limit: 'Limite', Date: 'Data', Attachments: 'Anexos', Body: 'Corpo', Truncated: 'Truncado',
      full: 'completo', 'No emails found': 'Nenhum e-mail encontrado', 'Select an email': 'Selecione um e-mail',
      Messages: 'Mensagens', 'Filter by sender': 'Filtrar por remetente', 'Filter by recipient': 'Filtrar por destinatário',
      'Subject contains': 'Assunto contém',
      'How Today Gmail works': 'Como o Today Gmail funciona',
      'This admin panel': 'Este painel admin',
      'Send a Today email login code': 'Envia um código de login por e-mail do Today',
      'Verify the code and save the single account session': 'Verifica o código e salva a sessão da única conta',
      'List Gmail metadata with a JSON prompt': 'Lista metadados do Gmail com um prompt JSON',
      'Fetch the full body of exactly one email': 'Busca o corpo completo de exatamente um e-mail',
      'Recent request log entries': 'Entradas recentes do registro de pedidos',
      'Read the active config and tunnel state': 'Lê a configuração ativa e o estado do túnel',
      'Request JSON': 'JSON do pedido', 'live response': 'resposta ao vivo',
      'Session status': 'Estado da sessão', 'List emails': 'Listar e-mails', 'Get one full email': 'Obter um e-mail completo',
      'Shows whether one Today account is connected and the active tunnel link.': 'Mostra se uma conta Today está conectada e o link de túnel ativo.',
      'Returns metadata only. Filters are optional. limit is clamped to 25.': 'Retorna só metadados. Filtros opcionais. limit limitado a 25.',
      'One email per call. Use an id from list, or pass from, to, subject and date directly.': 'Um e-mail por chamada. Use um id da lista, ou passe from, to, subject e date direto.',
      'Request log': 'Registro de pedidos', time: 'hora', method: 'método', path: 'rota', status: 'status',
      'No logs yet': 'Ainda sem registros', 'Nothing yet': 'Nada por aqui', 'Reading the last calls': 'Lendo as últimas chamadas',
      General: 'Geral', Appearance: 'Aparência', Language: 'Idioma', Light: 'Claro', Dark: 'Escuro',
      'Interface theme': 'Tema da interface',
      'Select the display theme of the application.': 'Selecione o tema de exibição do aplicativo.',
      'Interface language. Applies right away.': 'Idioma da interface. Vale na hora.',
      Version: 'Versão', Origin: 'Origem', 'Requests stay on the same origin': 'Os pedidos ficam na mesma origem',
      'Public link': 'Link público', 'A cloudflare tunnel is live.': 'Um túnel cloudflare está ativo.',
      'Runtime config': 'Configuração do runtime',
      About: 'Sobre', 'Today build': 'Build do Today', 'Today version': 'Versão do Today',
      'Reconnect account': 'Reconectar conta', 'Tunnel link copied': 'Link do túnel copiado',
      'API key required': 'Chave de API necessária',
      'Enter the api_key from config.json to unlock this panel.': 'Digite a api_key do config.json para desbloquear este painel.',
      'API key': 'Chave de API',
      'Paste your api_key': 'Cole sua api_key',
      'Show key': 'Mostrar chave',
      'Hide key': 'Ocultar chave',
      Unlock: 'Desbloquear',
      'Stored only in this browser. Read it from config.json.': 'Salva apenas neste navegador. Veja em config.json.',
      'API key is required': 'A chave de API é obrigatória',
      'Connected Gmail account': 'Conta Gmail conectada',
      'Connect Gmail to generate a sign in link.': 'Conecte o Gmail para gerar um link de acesso.',
      'No Gmail accounts connected': 'Nenhuma conta Gmail conectada',
    },
    ja: {
      'Today Gmail': 'Today Gmail',
      'Mail panel': 'メールパネル',
      Mail: 'メール', Account: 'アカウント', Docs: 'ドキュメント', Logs: 'ログ', Settings: '設定',
 'Connect Gmail account': 'Gmail アカウントを接続', 'Connect Gmail': 'Gmail を接続', 'Disconnect Gmail': 'Gmail を切断', 'Confirm disconnect': '切断を確認', 'Open': '開く', 'Connected': '接続済み', 'Open this link and sign in with the Google account to connect:': 'このリンクを開き、接続する Google アカウントでサインインしてください：', 'Waiting for the sign in to finish': 'サインインの完了を待っています', 'Start a Gmail OAuth link, open it, sign in, and the panel polls the result automatically.': 'Gmail OAuth リンクを作成し、開いてサインインすると、パネルが自動で結果を確認します。', 'The Gmail connection was removed': 'Gmail 接続を解除しました', 'Remove this Gmail from the Today account?': 'この Gmail を Today アカウントから削除しますか？',
 'Direct': 'ダイレクト', 'Accounts': 'Gmail アカウント', 'Loading': '読み込み中', 'Gmail slots used': '個の Gmail スロットを使用中', 'Press List Gmail accounts': '先に List Gmail accounts を押してください', 'List Gmail straight from the Today connector api, no model prompt': 'Today connector api から直接 Gmail を一覧取得、モデル プロンプト不要', 'The answer comes straight from the connector endpoint, so it is instant and never invented.': '回答は connector エンドポイントから直接届くため、即時かつ決して捏造されません。',
      'Search and read Gmail through the connected Today account': '接続済みの Today アカウントで Gmail を検索・閲覧します',
      'Connect the one Today account used for Gmail': 'Gmail 用に使う 1 つの Today アカウントを接続します',
      'REST endpoints with runnable examples': '実行できる例付きの REST エンドポイント',
      'Recent panel and API activity': 'パネルと API の最近のアクティビティ',
      'Appearance, session and runtime': '外観、セッション、ランタイム',
      Refresh: '更新', Clear: '消去', Search: '検索', Cancel: 'キャンセル', Close: '閉じる',
      Copy: 'コピー', Copied: 'コピーしました', Done: '完了', Verify: '認証', Loading: '読み込み中',
      'Send code': 'コードを送信', 'Send again': '再送信', Disconnect: '切断',
      'Could not load': '読み込めませんでした', 'Try again': '再試行', Run: '実行', Running: '実行中',
      Session: 'セッション', Connected: '接続済み', 'Not connected yet': '未接続',
      'Connected account': '接続済みアカウント', Tunnel: 'トンネル',
      'Connect Today account': 'Today アカウントを接続',
      'Disconnect the saved Today session?': '保存済みの Today セッションを切断しますか？',
      'Today session removed': 'Today セッションを削除しました',
      'OTP is sent by Today': 'OTP は Today が送信します',
      'Code from the email': 'メールの確認コード',
      'That email looks incomplete': 'メールアドレスが不完全なようです',
      'Paste the code first': '先にコードを貼り付けてください',
      'Enter the code from the email': 'メールの確認コードを入力してください',
      'One Today account only. The session cookie is stored on the server.': 'Today アカウントは 1 つのみ。セッション Cookie はサーバーに保存されます。',
      'Connect Gmail inside the Today app for the same account. This panel only signs in to Today and saves the session cookie.':
        '同じアカウントで Today アプリ内から Gmail を接続してください。このパネルは Today へのサインインとセッション Cookie の保存のみを行います。',
      Model: 'モデル', 'Active model': '使用中のモデル', From: '差出人', To: '宛先', Subject: '件名',
      Limit: '件数', Date: '日付', Attachments: '添付ファイル', Body: '本文', Truncated: '切り詰め',
      full: '全文', 'No emails found': 'メールが見つかりません', 'Select an email': 'メールを選択してください',
      Messages: 'メッセージ', 'Filter by sender': '差出人で絞り込み', 'Filter by recipient': '宛先で絞り込み',
      'Subject contains': '件名に含む',
      'How Today Gmail works': 'Today Gmail の仕組み',
      'This admin panel': 'この管理パネル',
      'Send a Today email login code': 'Today のメールログインコードを送信',
      'Verify the code and save the single account session': 'コードを認証して単一アカウントのセッションを保存',
      'List Gmail metadata with a JSON prompt': 'JSON プロンプトで Gmail のメタデータを一覧表示',
      'Fetch the full body of exactly one email': 'ちょうど 1 通のメールの全文を取得',
      'Recent request log entries': '最近のリクエストログ項目',
      'Read the active config and tunnel state': '現在の設定とトンネル状態を取得',
      'Request JSON': 'リクエスト JSON', 'live response': 'ライブレスポンス',
      'Session status': 'セッション状態', 'List emails': 'メール一覧', 'Get one full email': 'メール 1 通を全文取得',
      'Shows whether one Today account is connected and the active tunnel link.': 'Today アカウントが接続済みかと有効なトンネルリンクを表示します。',
      'Returns metadata only. Filters are optional. limit is clamped to 25.': 'メタデータのみ返します。フィルターは任意。limit は 25 までです。',
      'One email per call. Use an id from list, or pass from, to, subject and date directly.': '1 回の呼び出しで 1 通。一覧の id を使うか、from・to・subject・date を直接渡します。',
      'Request log': 'リクエストログ', time: '時刻', method: 'メソッド', path: 'パス', status: 'ステータス',
      'No logs yet': 'ログはまだありません', 'Nothing yet': 'まだ何もありません', 'Reading the last calls': '最近の呼び出しを読み込み中',
      General: '一般', Appearance: '外観', Language: '言語', Light: 'ライト', Dark: 'ダーク',
      'Interface theme': 'インターフェーステーマ',
      'Select the display theme of the application.': 'アプリケーションの表示テーマを選択します。',
      'Interface language. Applies right away.': 'インターフェースの言語。すぐに反映されます。',
      Version: 'バージョン', Origin: 'オリジン', 'Requests stay on the same origin': 'リクエストは同一オリジンで行われます',
      'Public link': '公開リンク', 'A cloudflare tunnel is live.': 'cloudflare トンネルが有効です。',
      'Runtime config': 'ランタイム設定',
      About: '情報', 'Today build': 'Today ビルド', 'Today version': 'Today バージョン',
      'Reconnect account': 'アカウントを再接続', 'Tunnel link copied': 'トンネルリンクをコピーしました',
      'API key required': 'API キーが必要です',
      'Enter the api_key from config.json to unlock this panel.': 'このパネルを開くには config.json の api_key を入力してください。',
      'API key': 'API キー',
      'Paste your api_key': 'api_key を貼り付け',
      'Show key': 'キーを表示',
      'Hide key': 'キーを隠す',
      Unlock: 'ロック解除',
      'Stored only in this browser. Read it from config.json.': 'このブラウザにのみ保存されます。config.json から確認できます。',
      'API key is required': 'API キーを入力してください',
      'Connected Gmail account': '接続済み Gmail アカウント',
      'Connect Gmail to generate a sign in link.': 'Gmail を接続するとサインインリンクが生成されます。',
      'No Gmail accounts connected': '接続済みの Gmail アカウントはありません',
    },
    ko: {
      'Today Gmail': 'Today Gmail',
      'Mail panel': '메일 패널',
      Mail: '메일', Account: '계정', Docs: '문서', Logs: '로그', Settings: '설정',
 'Connect Gmail account': 'Gmail 계정 연결', 'Connect Gmail': 'Gmail 연결', 'Disconnect Gmail': 'Gmail 연결 해제', 'Confirm disconnect': '연결 해제 확인', 'Open': '열기', 'Connected': '연결됨', 'Open this link and sign in with the Google account to connect:': '이 링크를 열고 연결할 Google 계정으로 로그인하세요:', 'Waiting for the sign in to finish': '로그인 완료를 기다리는 중', 'Start a Gmail OAuth link, open it, sign in, and the panel polls the result automatically.': 'Gmail OAuth 링크를 만들고 열어 로그인하면 패널이 자동으로 결과를 확인합니다.', 'The Gmail connection was removed': 'Gmail 연결이 제거되었습니다', 'Remove this Gmail from the Today account?': '이 Gmail을 Today 계정에서 제거할까요?',
 'Direct': '다이렉트', 'Accounts': 'Gmail 계정', 'Loading': '불러오는 중', 'Gmail slots used': '개의 Gmail 슬롯 사용 중', 'Press List Gmail accounts': '먼저 List Gmail accounts를 누르세요', 'List Gmail straight from the Today connector api, no model prompt': 'Today connector api에서 Gmail을 바로 나열, 모델 프롬프트 없음', 'The answer comes straight from the connector endpoint, so it is instant and never invented.': '답변이 connector 엔드포인트에서 바로 오므로 즉시이며 절대 날조되지 않습니다.',
      'Search and read Gmail through the connected Today account': '연결된 Today 계정으로 Gmail을 검색하고 읽습니다',
      'Connect the one Today account used for Gmail': 'Gmail에 쓰이는 하나의 Today 계정을 연결합니다',
      'REST endpoints with runnable examples': '실행 가능한 예제가 있는 REST 엔드포인트',
      'Recent panel and API activity': '패널과 API의 최근 활동',
      'Appearance, session and runtime': '테마, 세션 및 런타임',
      Refresh: '새로 고침', Clear: '지우기', Search: '검색', Cancel: '취소', Close: '닫기',
      Copy: '복사', Copied: '복사됨', Done: '완료', Verify: '인증', Loading: '불러오는 중',
      'Send code': '코드 보내기', 'Send again': '다시 보내기', Disconnect: '연결 해제',
      'Could not load': '불러오지 못했습니다', 'Try again': '다시 시도', Run: '실행', Running: '실행 중',
      Session: '세션', Connected: '연결됨', 'Not connected yet': '아직 연결되지 않음',
      'Connected account': '연결된 계정', Tunnel: '터널',
      'Connect Today account': 'Today 계정 연결',
      'Disconnect the saved Today session?': '저장된 Today 세션의 연결을 해제할까요?',
      'Today session removed': 'Today 세션이 제거되었습니다',
      'OTP is sent by Today': 'OTP는 Today가 보냅니다',
      'Code from the email': '이메일의 인증 코드',
      'That email looks incomplete': '이메일 주소가 불완전한 것 같습니다',
      'Paste the code first': '먼저 코드를 붙여넣으세요',
      'Enter the code from the email': '이메일의 인증 코드를 입력하세요',
      'One Today account only. The session cookie is stored on the server.': 'Today 계정은 하나만 지원합니다. 세션 쿠키는 서버에 저장됩니다.',
      'Connect Gmail inside the Today app for the same account. This panel only signs in to Today and saves the session cookie.':
        '같은 계정으로 Today 앱 안에서 Gmail을 연결하세요. 이 패널은 Today 로그인과 세션 쿠키 저장만 합니다.',
      Model: '모델', 'Active model': '사용 중인 모델', From: '보낸 사람', To: '받는 사람', Subject: '제목',
      Limit: '개수', Date: '날짜', Attachments: '첨부 파일', Body: '본문', Truncated: '잘림',
      full: '전체', 'No emails found': '메일을 찾을 수 없습니다', 'Select an email': '메일을 선택하세요',
      Messages: '메일', 'Filter by sender': '보낸 사람으로 필터', 'Filter by recipient': '받는 사람으로 필터',
      'Subject contains': '제목 포함',
      'How Today Gmail works': 'Today Gmail의 동작 방식',
      'This admin panel': '이 관리 패널',
      'Send a Today email login code': 'Today 이메일 로그인 코드를 보냅니다',
      'Verify the code and save the single account session': '코드를 인증하고 단일 계정 세션을 저장합니다',
      'List Gmail metadata with a JSON prompt': 'JSON 프롬프트로 Gmail 메타데이터를 나열합니다',
      'Fetch the full body of exactly one email': '정확히 한 통의 메일 본문 전체를 가져옵니다',
      'Recent request log entries': '최근 요청 로그 항목',
      'Read the active config and tunnel state': '현재 설정과 터널 상태를 읽어 옵니다',
      'Request JSON': '요청 JSON', 'live response': '실시간 응답',
      'Session status': '세션 상태', 'List emails': '메일 목록', 'Get one full email': '메일 한 통 전문 가져오기',
      'Shows whether one Today account is connected and the active tunnel link.': 'Today 계정 연결 여부와 활성 터널 링크를 보여 줍니다.',
      'Returns metadata only. Filters are optional. limit is clamped to 25.': '메타데이터만 반환합니다. 필터는 선택 사항이며 limit은 최대 25입니다.',
      'One email per call. Use an id from list, or pass from, to, subject and date directly.': '호출당 메일 한 통. 목록의 id를 쓰거나 from, to, subject, date를 직접 전달하세요.',
      'Request log': '요청 로그', time: '시각', method: '메서드', path: '경로', status: '상태',
      'No logs yet': '아직 로그가 없습니다', 'Nothing yet': '아직 없습니다', 'Reading the last calls': '최근 호출을 읽는 중',
      General: '일반', Appearance: '테마', Language: '언어', Light: '라이트', Dark: '다크',
      'Interface theme': '인터페이스 테마',
      'Select the display theme of the application.': '애플리케이션의 표시 테마를 선택합니다.',
      'Interface language. Applies right away.': '인터페이스 언어. 즉시 적용됩니다.',
      Version: '버전', Origin: '오리진', 'Requests stay on the same origin': '요청은 같은 오리진에서 유지됩니다',
      'Public link': '공개 링크', 'A cloudflare tunnel is live.': 'cloudflare 터널이 활성 상태입니다.',
      'Runtime config': '런타임 설정',
      About: '정보', 'Today build': 'Today 빌드', 'Today version': 'Today 버전',
      'Reconnect account': '계정 다시 연결', 'Tunnel link copied': '터널 링크가 복사되었습니다',
      'API key required': 'API 키가 필요합니다',
      'Enter the api_key from config.json to unlock this panel.': '이 패널을 열려면 config.json의 api_key를 입력하세요.',
      'API key': 'API 키',
      'Paste your api_key': 'api_key 붙여넣기',
      'Show key': '키 표시',
      'Hide key': '키 숨기기',
      Unlock: '잠금 해제',
      'Stored only in this browser. Read it from config.json.': '이 브라우저에만 저장됩니다. config.json에서 확인하세요.',
      'API key is required': 'API 키를 입력해야 합니다',
      'Connected Gmail account': '연결된 Gmail 계정',
      'Connect Gmail to generate a sign in link.': 'Gmail을 연결하면 로그인 링크가 생성됩니다.',
      'No Gmail accounts connected': '연결된 Gmail 계정이 없습니다',
    },
  };

  const PATTERNS = {
    id: [
      [/^Model set to (.+)$/, 'Model diatur ke $1'],
      [/^Code sent to (.+)$/, 'Kode dikirim ke $1'],
      [/^Today account connected as (.+)$/, 'Akun Today terhubung sebagai $1'],
      [/^(\d+) of (\d+)$/, '$1 dari $2'],
    ],
    'zh-CN': [
      [/^Model set to (.+)$/, '模型已设为 $1'],
      [/^Code sent to (.+)$/, '验证码已发送至 $1'],
      [/^Today account connected as (.+)$/, 'Today 账号已连接为 $1'],
      [/^(\d+) of (\d+)$/, '共 $2 条，显示 $1 条'],
    ],
    'zh-TW': [
      [/^Model set to (.+)$/, '模型已設為 $1'],
      [/^Code sent to (.+)$/, '驗證碼已傳送至 $1'],
      [/^Today account connected as (.+)$/, 'Today 帳號已連線為 $1'],
      [/^(\d+) of (\d+)$/, '共 $2 筆，顯示 $1 筆'],
    ],
    'pt-BR': [
      [/^Model set to (.+)$/, 'Modelo definido como $1'],
      [/^Code sent to (.+)$/, 'Código enviado para $1'],
      [/^Today account connected as (.+)$/, 'Conta Today conectada como $1'],
      [/^(\d+) of (\d+)$/, '$1 de $2'],
    ],
    ja: [
      [/^Model set to (.+)$/, 'モデルを $1 に設定しました'],
      [/^Code sent to (.+)$/, '$1 にコードを送信しました'],
      [/^Today account connected as (.+)$/, 'Today アカウントを $1 として接続しました'],
      [/^(\d+) of (\d+)$/, '$2 件中 $1 件'],
    ],
    ko: [
      [/^Model set to (.+)$/, '모델이 $1(으)로 설정되었습니다'],
      [/^Code sent to (.+)$/, '$1에 코드를 보냈습니다'],
      [/^Today account connected as (.+)$/, 'Today 계정이 $1(으)로 연결되었습니다'],
      [/^(\d+) of (\d+)$/, '$2개 중 $1개'],
    ],
  };

  const ATTRS = ['placeholder', 'title', 'aria-label'];
  let lang = 'en';
  let observer = null;
  let queued = false;

  function translate(text) {
    if (lang === 'en') return text;
    const dict = DICT[lang];
    if (dict && Object.prototype.hasOwnProperty.call(dict, text)) return dict[text];
    const rules = PATTERNS[lang] || [];
    for (let i = 0; i < rules.length; i++) {
      if (rules[i][0].test(text)) return text.replace(rules[i][0], rules[i][1]);
    }
    return text;
  }

  function applyNode(node) {
    const src = node.__i18nSrc != null ? node.__i18nSrc : node.nodeValue;
    const out = translate(src);
    node.__i18nSrc = src;
    if (out !== node.nodeValue) node.nodeValue = out;
  }

  function walk(root) {
    if (!root) return;
    if (root.nodeType === 3) {
      if (root.nodeValue && root.nodeValue.trim()) applyNode(root);
      return;
    }
    if (root.nodeType !== 1) return;
    if (root.tagName === 'SCRIPT' || root.tagName === 'STYLE') return;
    for (let i = 0; i < root.childNodes.length; i++) walk(root.childNodes[i]);
    ATTRS.forEach((name) => {
      const value = root.getAttribute && root.getAttribute(name);
      if (!value) return;
      const key = 'data-i18n-' + name;
      const src = root.getAttribute(key) || value;
      const out = translate(src);
      root.setAttribute(key, src);
      if (out !== value) root.setAttribute(name, out);
    });
  }

  function observe() {
    observer.observe(document.body, {
      childList: true,
      subtree: true,
      characterData: true,
      attributes: true,
      attributeFilter: ATTRS,
    });
  }

  function apply() {
    if (!document.body) return;
    queued = false;
    if (observer) observer.disconnect();
    walk(document.body);
    if (observer && lang !== 'en') observe();
  }

  function flush() {
    queued = false;
    if (!observer) return;
    observer.disconnect();
    walk(document.body);
    if (lang !== 'en') observe();
  }

  function start() {
    if (observer) return;
    observer = new MutationObserver(() => {
      if (queued) return;
      queued = true;
      requestAnimationFrame(flush);
    });
    apply();
  }

  function set(next) {
    lang = next === 'en' || DICT[next] ? next : 'en';
    document.documentElement.setAttribute('lang', lang);
    apply();
  }

  return {
    LANGS,
    t: translate,
    set,
    start,
    apply,
    get current() { return lang; },
  };
})();

window.I18N = I18N;
window.T = I18N.t;
