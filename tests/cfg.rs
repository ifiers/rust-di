//! 구조체와 필드에 붙인 `#[cfg(..)]`는 `Provide` 구현에도 걸린다.
//! `cfg(any())`는 늘 거짓이고 `cfg(all())`는 늘 참이다.

use std::sync::Arc;

use di::Provide;

struct Port(u16);

// 꺼진 쪽은 구조체와 구현이 모두 사라져, 이름이 같은 켜진 쪽과 겹치지 않는다.
di::container! {
    #[cfg(any())]
    struct Container {
        port: Port,
    }
}

di::container! {
    /// 문서와 다른 속성이 섞여도 cfg를 찾는다.
    #[derive(Clone)]
    #[cfg(all())]
    struct Container {
        #[cfg(any())]
        port: Port,
        /// 같은 타입을 반대 조건으로 등록할 수 있다.
        #[cfg(all())]
        #[allow(clippy::struct_field_names)]
        admin_port: Port,
        #[cfg(all())]
        #[cfg(any())]
        off_when_any_cfg_is_off: Missing,
    }
}

#[test]
fn only_enabled_fields_are_provided() {
    let container = Container {
        admin_port: Arc::new(Port(8)),
    };

    let port: Arc<Port> = container.clone().provide();

    assert_eq!(port.0, 8);
}

// 속성을 하나씩 훑어도 긴 문서 주석이 재귀 한도(128)에 걸리지 않는다.
macro_rules! long_docs {
    ($($line:literal)*) => {
        di::container! {
            $(#[doc = $line])*
            #[cfg(any())]
            struct LongDocs {
                $(#[doc = $line])*
                port: Port,
            }
        }
    };
}

// 다른 매크로가 `$meta:meta`로 받아 넘긴 속성은 안이 보이지 않는 조각 하나로 온다.
macro_rules! forwarded_docs {
    ($(#[$meta:meta])* $name:ident) => {
        di::container! {
            $(#[$meta])*
            struct $name {
                port: Port,
            }
        }
    };
}

macro_rules! long_forwarded_docs {
    ($($line:literal)*) => {
        forwarded_docs! { $(#[doc = $line])* #[allow(dead_code)] LongForwardedDocs }
    };
}

long_forwarded_docs! {
    "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" ""
    "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" ""
    "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" ""
    "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" ""
    "" "" "" "" "" "" "" ""
}

long_docs! {
    "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" ""
    "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" ""
    "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" ""
    "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" ""
    "" "" "" "" "" "" "" ""
}
