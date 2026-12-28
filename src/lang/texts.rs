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
        "touch-shell: opens the environment in this terminal.\n\n\
         Alt+Q back   Alt+W home   Alt+E recent   Alt+R notifications\n\n\
         touch-shell screen    on the screen of a device without a desktop\n\
         touch-shell version   the version\n\
         touch-shell notify TITLE TEXT   a notification, from any program\n\
         touch-shell help      this text",
        "touch-shell: abre el entorno en esta terminal.\n\n\
         Alt+Q atrás   Alt+W inicio   Alt+E recientes   Alt+R notificaciones\n\n\
         touch-shell screen    en la pantalla de un aparato sin escritorio\n\
         touch-shell version   la versión\n\
         touch-shell notify TÍTULO TEXTO   un aviso, desde cualquier programa\n\
         touch-shell help      este texto",
        "touch-shell: 이 터미널에서 환경을 엽니다.\n\n\
         Alt+Q 뒤로   Alt+W 홈   Alt+E 최근 앱   Alt+R 알림\n\n\
         touch-shell screen    데스크톱 없는 기기의 화면에서 실행\n\
         touch-shell version   버전\n\
         touch-shell notify 제목 내용   프로그램에서 알림 보내기\n\
         touch-shell help      이 도움말",
    ),
];
