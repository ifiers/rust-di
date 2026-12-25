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
//!     // 이렇게 쓴다: 필요한 포트가 시그니처에 보인다.
//!     fn new(clock: Arc<dyn Clock>) -> Self {
//!         Self { clock }
//!     }
//!
//!     // 이렇게 쓰지 않는다: fn new(container: &impl di::Provide<dyn Clock>) -> Self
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
/// 인스턴스는 선언한 모듈 안에서 구조체 식으로 만든다. 빠진 필드는 컴파일 오류다.
///
/// 구조체와 필드에 붙인 속성은 구조체에만 옮겨지고 `Provide` 구현에는 붙지 않는다. 그래서 필드에
/// `#[cfg(..)]`를 붙이면 꺼진 빌드가 컴파일되지 않는다(E0609). 컨테이너 선언을 통째로 나눈다.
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
/// 선언한 모듈 밖에서 필드에 접근(E0616). 컨테이너 타입이 보이는 곳에서는 `Provide`로 꺼낼 수 있으므로,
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
        $(#[$meta:meta])*
        $vis:vis struct $name:ident {
            $( $(#[$field_meta:meta])* $field:ident : $service:ty ),* $(,)?
        }
    ) => {
        $(#[$meta])*
        $vis struct $name {
            $( $(#[$field_meta])* $field: ::std::sync::Arc<$service>, )*
        }

        $(
            impl $crate::Provide<$service> for $name {
                fn provide(&self) -> ::std::sync::Arc<$service> {
                    ::std::sync::Arc::clone(&self.$field)
                }
            }
        )*
    };
}

/// README의 예를 문서 시험으로 컴파일하고 돌린다.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;
