//! Key, English, Spanish and Korean.
pub const TEXTS: &[(&str, &str, &str, &str)] = &[
    ("home", "Home", "Inicio", "홈"),
    ("recents", "Recent", "Recientes", "최근 앱"),
    ("exit", "Exit", "Salir", "종료"),
    ("settings", "Settings", "Ajustes", "설정"),
    ("brightness", "Brightness", "Brillo", "밝기"),
    (
        "cannot change",
        "This device does not allow it",
        "Este aparato no lo permite",
        "이 기기에서는 바꿀 수 없음",
    ),
    ("battery", "Battery", "Batería", "배터리"),
    ("charging", "{} %, charging", "{} %, cargando", "{} %, 충전 중"),
    ("no battery", "Without battery", "Sin batería", "배터리 없음"),
    ("screen keyboard", "On-screen keyboard", "Teclado en pantalla", "화면 키보드"),
    ("keyboard auto", "Automatic", "Automático", "자동"),
    ("always", "Always", "Siempre", "항상"),
    ("never", "Never", "Nunca", "사용 안 함"),
    ("quiet", "Do not disturb", "No molestar", "방해 금지"),
    ("yes", "Yes", "Sí", "켬"),
    ("no", "No", "No", "끔"),
    ("on", "On", "Encendido", "켜짐"),
    ("off", "Off", "Apagado", "꺼짐"),
    ("language", "Language", "Idioma", "언어"),
    ("system language", "That of the system", "El del sistema", "시스템 언어"),
    ("text size", "Text size", "Tamaño de letra", "글자 크기"),
    ("small", "Small", "Pequeña", "작게"),
    ("normal", "Normal", "Normal", "보통"),
    ("large", "Large", "Grande", "크게"),
    ("sleep after", "Turn the screen off", "Apagar la pantalla", "화면 끄기"),
    ("after minutes", "After {} min", "A los {} min", "{}분 후"),
    (
        "no screen",
        "This only works on Linux, without a desktop",
        "Esto solo funciona en Linux, sin escritorio",
        "데스크톱 없는 Linux에서만 됩니다",
    ),
    (
        "mirror",
        "This is the screen of the device: touch it with the mouse. q: exit",
        "Es la pantalla del aparato: tócala con el mouse. q: salir",
        "기기의 화면입니다. 마우스로 누르세요. q: 종료",
    ),
    (
        "mirror dark",
        "The screen is off: touch it to turn it on. q: exit",
        "La pantalla está apagada: tócala para encenderla. q: salir",
        "화면이 꺼져 있습니다. 누르면 켜집니다. q: 종료",
    ),
    (
        "nothing to mirror",
        "There is no madang screen here, or it is of another user",
        "Aquí no hay un madang screen, o es de otro usuario",
        "여기에는 madang screen이 없거나 다른 사용자의 것입니다",
    ),
    ("mirror closed", "The screen has been closed", "La pantalla se cerró", "화면이 닫혔습니다"),
    ("volume", "Volume", "Volumen", "음량"),
    (
        "no sound",
        "There is no sound on this device",
        "Este aparato no tiene sonido",
        "이 기기에는 소리가 없습니다",
    ),
    ("power", "Turn off?", "¿Apagar?", "전원을 끌까요?"),
    ("turn off", "Turn off", "Apagar", "전원 끄기"),
    ("restart", "Restart", "Reiniciar", "다시 시작"),
    ("turning off", "Turning off…", "Apagando…", "전원을 끄는 중…"),
    ("restarting", "Restarting…", "Reiniciando…", "다시 시작하는 중…"),
    ("not allowed", "The system does not allow it", "El sistema no lo permite", "시스템이 허용하지 않습니다"),
    ("searching", "Searching…", "Buscando…", "찾는 중…"),
    ("radio off", "It is off", "Está apagado", "꺼져 있습니다"),
    ("connecting", "Connecting…", "Conectando…", "연결 중…"),
    ("connected", "Connected", "Conectado", "연결됨"),
    ("saved", "Saved", "Guardado", "저장됨"),
    ("with password", "With password", "Con contraseña", "비밀번호 있음"),
    ("write code", "Write {} on it", "Escribe {} en él", "그 기기에 {} 입력"),
    ("connected to", "Connected to {}", "Conectado a {}", "{}에 연결됨"),
    ("could not connect", "Could not connect to {}", "No se pudo conectar a {}", "{}에 연결할 수 없음"),
    (
        "confirm disconnect",
        "Touch {} again to disconnect it",
        "Toca {} otra vez para desconectar",
        "연결을 끊으려면 {}을(를) 다시 누르세요",
    ),
    (
        "confirm forget",
        "Touch ✕ again to forget {}",
        "Toca ✕ otra vez para olvidar {}",
        "{}을(를) 지우려면 ✕를 다시 누르세요",
    ),
    ("password of", "Password of {}", "Contraseña de {}", "{} 비밀번호"),
    (
        "write password",
        "Write the password first",
        "Escribe primero la contraseña",
        "먼저 비밀번호를 입력하세요",
    ),
    ("see", "Show", "Ver", "보기"),
    ("hide", "Hide", "Ocultar", "숨기기"),
    ("connect", "Connect", "Conectar", "연결"),
    ("version", "Version", "Versión", "버전"),
    (
        "could not save",
        "The settings could not be saved: {}",
        "No se pudieron guardar los ajustes: {}",
        "설정을 저장할 수 없음: {}",
    ),
    ("notifications", "Notifications", "Notificaciones", "알림"),
    ("no notifications", "There are no notifications", "No hay notificaciones", "알림이 없습니다"),
    ("clear all", "Clear all", "Borrar todo", "모두 지우기"),
    ("wants you", "Wants your attention", "Pide tu atención", "확인이 필요합니다"),
    ("now", "now", "ahora", "지금"),
    ("minutes ago", "{} min ago", "hace {} min", "{}분 전"),
    ("hours ago", "{} h ago", "hace {} h", "{}시간 전"),
    ("terminal", "Terminal", "Terminal", "터미널"),
    ("files", "Files", "Archivos", "파일"),
    ("system", "System", "Sistema", "시스템"),
    ("nothing open", "Nothing is open", "No hay nada abierto", "열린 앱이 없습니다"),
    ("ended", "{} has ended", "{} terminó", "{} 종료됨"),
    ("ended badly", "{} ended with code {}", "{} terminó con el código {}", "{}이(가) 코드 {}(으)로 종료됨"),
    ("could not open", "{} could not be opened: {}", "No se pudo abrir {}: {}", "{}을(를) 열 수 없음: {}"),
    (
        "confirm exit",
        "Exit again to close what is open ({})",
        "Otra vez Salir para cerrar lo abierto ({})",
        "열린 앱({})을 닫으려면 다시 종료",
    ),
    (
        "help",
        "madang: opens the environment in this terminal.\n\n\
         Alt+Q back   Alt+W home   Alt+E recent   Alt+R notifications\n\n\
         madang screen    on the screen of a device without a desktop\n\
         madang mirror    sees and touches that screen from a terminal\n\
         madang version   the version\n\
         madang notify TITLE TEXT   a notification, from any program\n\
         madang help      this text",
        "madang: abre el entorno en esta terminal.\n\n\
         Alt+Q atrás   Alt+W inicio   Alt+E recientes   Alt+R notificaciones\n\n\
         madang screen    en la pantalla de un aparato sin escritorio\n\
         madang mirror    ve y toca esa pantalla desde una terminal\n\
         madang version   la versión\n\
         madang notify TÍTULO TEXTO   un aviso, desde cualquier programa\n\
         madang help      este texto",
        "madang: 이 터미널에서 환경을 엽니다.\n\n\
         Alt+Q 뒤로   Alt+W 홈   Alt+E 최근 앱   Alt+R 알림\n\n\
         madang screen    데스크톱 없는 기기의 화면에서 실행\n\
         madang mirror    터미널에서 그 화면을 보고 누르기\n\
         madang version   버전\n\
         madang notify 제목 내용   프로그램에서 알림 보내기\n\
         madang help      이 도움말",
    ),
];
