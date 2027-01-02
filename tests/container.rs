//! `container!`가 펼친 컨테이너의 동작. 컴파일되지 않아야 하는 것은 `container!`의 문서 시험이 본다.
//!
//! 매크로가 부르는 쪽의 `use`에 기대지 않는지도 보려고 `composition` 모듈은 아무것도 들여오지 않고,
//! `without_prelude` 모듈은 prelude까지 뺀다.

use std::sync::Arc;

use di::Provide;

trait Greet: Send + Sync {
    fn greet(&self) -> String;
}

struct Hello(&'static str);

impl Greet for Hello {
    fn greet(&self) -> String {
        format!("hello {}", self.0)
    }
}

struct Counter(u32);

mod composition {
    di::container! {
        /// 구조체와 필드에 붙인 속성은 그대로 옮겨진다.
        #[derive(Clone)]
        pub(crate) struct Container {
            /// 구체 타입
            counter: super::Counter,
            greet: dyn super::Greet,
        }
    }

    impl Container {
        pub(crate) fn new(
            counter: std::sync::Arc<super::Counter>,
            greet: std::sync::Arc<dyn super::Greet>,
        ) -> Self {
            Self { counter, greet }
        }
    }
}

#[no_implicit_prelude]
mod without_prelude {
    ::di::container! {
        pub(crate) struct Container {
            counter: super::Counter,
        }
    }

    impl Container {
        pub(crate) fn new(counter: ::std::sync::Arc<super::Counter>) -> Self {
            Self { counter }
        }
    }
}

use composition::Container;

#[test]
fn provide_returns_the_registered_arc_every_time() {
    let counter = Arc::new(Counter(3));
    let container = Container::new(Arc::clone(&counter), Arc::new(Hello("di")));

    let first: Arc<Counter> = container.provide();
    let second: Arc<Counter> = container.provide();

    assert!(Arc::ptr_eq(&first, &counter));
    assert!(Arc::ptr_eq(&second, &counter));
    assert_eq!(first.0, 3);
}

#[test]
fn a_dyn_trait_field_is_provided_as_the_same_trait_object() {
    let greet: Arc<dyn Greet> = Arc::new(Hello("di"));
    let container = Container::new(Arc::new(Counter(0)), Arc::clone(&greet));

    let provided: Arc<dyn Greet> = container.provide();

    assert!(Arc::ptr_eq(&provided, &greet));
    assert_eq!(provided.greet(), "hello di");
}

#[test]
fn a_cloned_container_shares_the_same_instances() {
    let container = Container::new(Arc::new(Counter(0)), Arc::new(Hello("di")));

    let original: Arc<Counter> = container.provide();
    let cloned: Arc<Counter> = container.clone().provide();

    assert!(Arc::ptr_eq(&original, &cloned));
}

#[test]
fn a_container_declared_without_the_prelude_provides_its_instance() {
    let counter = Arc::new(Counter(5));
    let container = without_prelude::Container::new(Arc::clone(&counter));

    let provided: Arc<Counter> = container.provide();

    assert!(Arc::ptr_eq(&provided, &counter));
}
