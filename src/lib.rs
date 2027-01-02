//! 컴파일 시점 DI.
//!
//! - [`container!`]: 앱의 조립 지점(composition root)에서 싱글턴 컨테이너 구조체를 선언한다.
//! - [`Provide`]: 컨테이너에서 등록한 타입을 꺼낸다. `container!`가 필드마다 구현한다.
//!
//! 등록하지 않은 타입을 꺼내거나 같은 타입을 두 번 등록하면 컴파일되지 않는다. 실행 중에 찾거나
//! 실패하는 일이 없다.
//!
//! # `Provide`를 쓰는 곳
//!
//! 조립 지점과, 조립 지점에서 펼쳐지는 매크로만 쓴다. 처리기와 어댑터는 필요한 포트를 생성자로 받고
//! `Provide`나 컨테이너를 받지 않는다(서비스 로케이터 금지). 받으면 무엇에 기대는지가 시그니처에서
//! 사라지고, 시험마다 컨테이너가 필요해진다.
//!
//! ```
//! use std::sync::Arc;
//!
//! trait Clock: Send + Sync {
//!     fn now(&self) -> u64;
//! }
//!
//! struct Greeter {
//!     clock: Arc<dyn Clock>,
//! }
//!
//! impl Greeter {
//!     // 필요한 포트가 시그니처에 보인다.
//!     fn new(clock: Arc<dyn Clock>) -> Self {
//!         Self { clock }
//!     }
//! }
//! ```

use std::sync::Arc;

/// 컨테이너에서 `T`를 꺼낸다. [`container!`]가 필드마다 구현한다.
///
/// 조립 지점과 조립 지점에서 펼쳐지는 매크로만 쓴다. 처리기와 어댑터는 이 트레이트를 받지 않고
/// 필요한 포트를 생성자로 받는다([까닭](crate#provide를-쓰는-곳)).
pub trait Provide<T: ?Sized> {
    /// 등록된 인스턴스를 꺼낸다. 싱글턴이라 같은 `Arc`를 복제해 준다.
    fn provide(&self) -> Arc<T>;
}

/// 싱글턴 컨테이너 구조체를 선언한다. `필드: 타입`마다 비공개 필드 `Arc<타입>`과
/// [`Provide<타입>`](Provide) 구현을 펼친다.
///
/// 인스턴스는 선언한 모듈이나 그 하위 모듈에서 구조체 식으로 만든다. 빠진 필드는 컴파일 오류다.
///
/// 구조체와 필드에 붙인 속성은 구조체에 그대로 옮겨진다. `Provide` 구현에는 `#[cfg(..)]`와 `#[allow(..)]`,
/// `#[expect(..)]`만 걸리고(`expect`는 `allow`로 바뀐다), 매크로가 그 이름의 토큰을 볼 수 있어야 한다.
/// 그래서 다음 둘은 구현에 걸리지 않는다.
///
/// - `#[cfg_attr(.., cfg(..))]`처럼 `cfg_attr`로 감싼 속성: `#[cfg(..)]`처럼 바로 적는다.
/// - 다른 매크로가 `meta`나 `path` 같은 조각에 담아 넘긴 속성: 넘기는 매크로가 속성을 `tt`로 받는다.
///
/// 구조체나 필드에 `#[deprecated]`를 붙이면 펼친 구현도 그것을 쓰는 코드라 `deprecated` 경고가 난다.
/// 같은 자리에 `#[allow(deprecated)]`를 함께 적는다.
///
/// 속성은 재귀로 훑는다. 구조체와 한 필드의 속성을 합쳐 문서 약 1,000줄이나 다른 속성 약 120개를
/// 넘으면 기본 재귀 한도(128)에 걸린다. 쓰는 crate에서 `#![recursion_limit = "256"]`처럼 한도를 올린다.
///
/// ```
/// use std::sync::Arc;
///
/// use di::Provide;
///
/// trait Clock: Send + Sync {
///     fn now(&self) -> u64;
/// }
///
/// struct FixedClock(u64);
///
/// impl Clock for FixedClock {
///     fn now(&self) -> u64 {
///         self.0
///     }
/// }
///
/// struct Settings {
///     name: String,
/// }
///
/// di::container! {
///     struct Container {
///         settings: Settings, // 필드 타입은 Arc<Settings>
///         clock: dyn Clock,   // 필드 타입은 Arc<dyn Clock>
///     }
/// }
///
/// let container = Container {
///     settings: Arc::new(Settings { name: "app".into() }),
///     clock: Arc::new(FixedClock(7)),
/// };
///
/// let clock: Arc<dyn Clock> = container.provide();
/// assert_eq!(clock.now(), 7);
/// let settings: Arc<Settings> = container.provide();
/// assert_eq!(settings.name, "app");
/// ```
///
/// # 컴파일되지 않는 것
///
/// 등록하지 않은 타입을 꺼냄(E0277, `Container: Provide<u64>` 없음):
///
/// ```compile_fail,E0277
/// di::container! { struct Container { port: u16 } }
///
/// fn take(container: &Container) {
///     let _ = di::Provide::<u16>::provide(container);
///     let _ = di::Provide::<u64>::provide(container);
/// }
/// ```
///
/// 같은 타입을 두 번 등록(E0119, impl 겹침). 둘 다 필요하면 뜻이 드러나는 새 타입으로 감싼다:
///
/// ```compile_fail,E0119
/// di::container! { struct Container { port: u16, admin_port: u16 } }
/// ```
///
/// 인스턴스를 빠뜨림(E0063):
///
/// ```compile_fail,E0063
/// di::container! { struct Container { port: u16, name: String } }
///
/// let container = Container { port: std::sync::Arc::new(1) };
/// ```
///
/// 선언한 모듈과 그 하위 모듈 밖에서 필드에 접근(E0616). crate 루트에 선언하면 모든 모듈이 하위 모듈이라
/// 막히지 않으므로, 조립 모듈을 따로 두고 거기에 선언한다. 컨테이너 타입이 보이는 곳에서는 `Provide`로 꺼낼 수 있으므로,
/// 꺼내기까지 막으려면 컨테이너를 조립 모듈 밖에 공개하지 않는다:
///
/// ```compile_fail,E0616
/// mod composition {
///     di::container! { pub struct Container { port: u16 } }
/// }
///
/// fn peek(container: &composition::Container) {
///     let _ = &container.port;
/// }
/// ```
#[macro_export]
macro_rules! container {
    (
        $(#[$($meta:tt)*])*
        $vis:vis struct $name:ident {
            $( $(#[$($field_meta:tt)*])* $field:ident : $service:ty ),* $(,)?
        }
    ) => {
        $(#[$($meta)*])*
        $vis struct $name {
            $( $(#[$($field_meta)*])* $field: $crate::__private::Arc<$service>, )*
        }

        $crate::__provide_fields! {
            [$(#[$($meta)*])*] $name
            $( [$(#[$($field_meta)*])*] $field: ($service) )*
        }
    };
}

/// 필드마다 구조체의 속성과 필드의 속성을 이어 [`__provide!`]에 넘긴다. 직접 쓰지 않는다.
#[doc(hidden)]
#[macro_export]
macro_rules! __provide_fields {
    ($metas:tt $name:ident $( $field_metas:tt $field:ident: $service:tt )*) => {
        $( $crate::__provide! { [] $metas $field_metas $name $field $service } )*
    };
}

/// 속성에서 `#[cfg(..)]`, `#[allow(..)]`, `#[expect(..)]`만 골라 `Provide` 구현에 붙인다. 직접 쓰지 않는다.
#[doc(hidden)]
#[macro_export]
macro_rules! __provide {
    // 끝: 모은 속성을 붙여 펼친다
    ([$($kept:tt)*] [] [] $name:ident $field:ident ($service:ty)) => {
        $($kept)*
        impl $crate::Provide<$service> for $name {
            fn provide(&self) -> $crate::__private::Arc<$service> {
                $crate::__private::Clone::clone(&self.$field)
            }
        }
    };
    // 구조체의 속성을 다 읽었으면 필드의 속성으로
    ($kept:tt [] $metas:tt $($item:tt)*) => {
        $crate::__provide! { $kept $metas [] $($item)* }
    };
    ([$($kept:tt)*] [#[cfg $args:tt] $($rest:tt)*] $($item:tt)*) => {
        $crate::__provide! { [$($kept)* #[cfg $args]] [$($rest)*] $($item)* }
    };
    ([$($kept:tt)*] [#[allow $args:tt] $($rest:tt)*] $($item:tt)*) => {
        $crate::__provide! { [$($kept)* #[allow $args]] [$($rest)*] $($item)* }
    };
    // 기대한 lint가 구현에서는 나지 않을 수 있어 `allow`로 바꾼다
    ([$($kept:tt)*] [#[expect $args:tt] $($rest:tt)*] $($item:tt)*) => {
        $crate::__provide! { [$($kept)* #[allow $args]] [$($rest)*] $($item)* }
    };
    // 문서 주석은 여덟 줄씩 버린다: 한 줄씩이면 긴 문서가 재귀 한도에 걸린다
    (
        $kept:tt
        [
            #[doc = $_1:tt] #[doc = $_2:tt] #[doc = $_3:tt] #[doc = $_4:tt]
            #[doc = $_5:tt] #[doc = $_6:tt] #[doc = $_7:tt] #[doc = $_8:tt]
            $($rest:tt)*
        ]
        $($item:tt)*
    ) => {
        $crate::__provide! { $kept [$($rest)*] $($item)* }
    };
    // 다른 매크로가 `$meta:meta`로 넘긴 속성은 토큰 하나로 온다. `cfg(..)`와 `allow(..)`, `expect(..)`는 토큰 둘이라 여기 걸리지 않는다
    (
        $kept:tt
        [
            #[$_1:tt] #[$_2:tt] #[$_3:tt] #[$_4:tt] #[$_5:tt] #[$_6:tt] #[$_7:tt] #[$_8:tt]
            $($rest:tt)*
        ]
        $($item:tt)*
    ) => {
        $crate::__provide! { $kept [$($rest)*] $($item)* }
    };
    ($kept:tt [#[$($other:tt)*] $($rest:tt)*] $($item:tt)*) => {
        $crate::__provide! { $kept [$($rest)*] $($item)* }
    };
}

/// 매크로가 펼친 코드가 쓰는 경로. `no_std` crate에는 `::std`가 없고 prelude가 없는 모듈에는 `Clone`이 없어
/// 이 crate를 거친다. 직접 쓰지 않는다.
#[doc(hidden)]
pub mod __private {
    pub use std::{clone::Clone, sync::Arc};
}

/// README의 예를 문서 시험으로 컴파일하고 돌린다.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
