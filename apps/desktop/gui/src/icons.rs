use std::sync::LazyLock;

use icondata_core::Icon as IconData;
use rune::text::icon::OwnedIcon;
use rune::{El, icon};

macro_rules! icons {
    ($($name:ident => $data:ident),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Icon { $($name),* }

        impl Icon {
            pub fn draw(self, size: f32) -> El {
                match self {
                    $(Self::$name => {
                        static ICON: LazyLock<OwnedIcon> =
                            LazyLock::new(|| outline(stringify!($name), icondata_lu::$data));
                        icon(ICON.clone(), size)
                    })*
                }
            }
        }
    };
}

icons! {
    Agenda => LuList,
    Attachment => LuPaperclip,
    Back => LuArrowLeft,
    Bell => LuBell,
    Calendar => LuCalendarDays,
    Check => LuCheck,
    ChevronDown => LuChevronDown,
    ChevronLeft => LuChevronLeft,
    ChevronRight => LuChevronRight,
    Close => LuX,
    Edit => LuPencil,
    Eye => LuEye,
    EyeOff => LuEyeOff,
    Filter => LuListFilter,
    Free => LuCircleDashed,
    Grip => LuGripVertical,
    Inbox => LuInbox,
    Link => LuExternalLink,
    Lock => LuLock,
    PanelLeft => LuPanelLeft,
    PanelRight => LuPanelRight,
    Person => LuUserRound,
    Phone => LuPhone,
    Place => LuMapPin,
    Plus => LuPlus,
    Repeat => LuRepeat,
    Room => LuDoorOpen,
    Search => LuSearch,
    Text => LuText,
    Trash => LuTrash2,
    Video => LuVideo,
    Week => LuColumns3,
}

fn outline(name: &'static str, data: IconData) -> OwnedIcon {
    let drawing = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{}</svg>"#,
        data.data
    );
    OwnedIcon::svg(name, drawing)
}
