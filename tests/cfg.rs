//! 구조체와 필드에 붙인 `#[cfg(..)]`는 `Provide` 구현에도 걸린다.
//! `cfg(any())`는 늘 거짓이고 `cfg(all())`는 늘 참이다.
//!
//! cfg를 고르려고 속성을 재귀로 훑으므로, 긴 문서가 재귀 한도에 걸리지 않는지도 본다.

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

// 다른 매크로가 속성을 `tt`로 받아 넘기면 cfg가 구현에도 걸린다.
macro_rules! forwarded_as_tt {
    (
        $(#[$($meta:tt)*])*
        struct $name:ident {
            $( $(#[$($field_meta:tt)*])* $field:ident: $service:ty, )*
        }
    ) => {
        di::container! {
            $(#[$($meta)*])*
            struct $name {
                $( $(#[$($field_meta)*])* $field: $service, )*
            }
        }
    };
}

forwarded_as_tt! {
    #[cfg(any())]
    struct Forwarded {
        port: Missing,
    }
}

forwarded_as_tt! {
    #[cfg(all())]
    struct Forwarded {
        #[cfg(any())]
        off: Missing,
        #[cfg(all())]
        port: Port,
    }
}

#[test]
fn cfg_forwarded_as_tt_reaches_the_provide_impl() {
    let container = Forwarded {
        port: Arc::new(Port(9)),
    };

    let port: Arc<Port> = container.provide();

    assert_eq!(port.0, 9);
}

// 문서가 재귀 한도(128)보다 길어도 펼쳐지고, 사이에 낀 cfg를 건너뛰지 않는다. 놓치면 `Missing`에서 막힌다.
macro_rules! long_docs {
    ($($line:literal)*) => {
        di::container! {
            $(#[doc = $line])*
            #[cfg(any())]
            $(#[doc = $line])*
            struct LongDocs {
                $(#[doc = $line])*
                port: Missing,
            }
        }
    };
}

// 다른 매크로가 `$meta:meta`로 받아 넘긴 속성은 안이 보이지 않는 조각 하나로 온다.
macro_rules! forwarded_docs {
    ($(#[$meta:meta])*) => {
        di::container! {
            $(#[$meta])*
            #[cfg(any())]
            $(#[$meta])*
            struct LongForwardedDocs {
                port: Missing,
            }
        }
    };
}

macro_rules! long_forwarded_docs {
    ($($line:literal)*) => {
        forwarded_docs! { $(#[doc = $line])* }
    };
}

// 132줄: 재귀 한도보다 길고 8의 배수가 아니라서, cfg가 여덟 개씩 건너뛰는 묶음의 가운데에 온다.
macro_rules! with_132_lines {
    ($target:ident) => {
        $target! {
            "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" ""
            "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" ""
            "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" ""
            "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" "" ""
        }
    };
}

with_132_lines!(long_docs);
with_132_lines!(long_forwarded_docs);
