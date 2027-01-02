# Changelog

버전 규칙은 [README](README.md#버전-규칙)에 있다.

## 0.1.0

첫 버전. 싱글턴 컨테이너를 선언하는 `container!`와 꺼내기 트레이트 `Provide`. 라이선스는 `MIT OR Apache-2.0`이다.

알려진 문제:

- `container!`의 구조체나 필드에 붙인 조건을 `#[cfg_attr(.., cfg(..))]`로 감싸거나 다른 매크로가 `meta`나 `path` 같은 조각에 담아 넘기면 `Provide` 구현에 걸리지 않아, 조건이 꺼진 빌드가 컴파일되지 않는다. `#[allow(..)]`와 `#[expect(..)]`도 그렇게 넘기면 구현에 걸리지 않아 경고가 남는다. 감싸지 않고 바로 적고, 넘기는 매크로는 속성을 `tt`로 받는다.
- `container!`의 구조체나 필드에 `#[deprecated]`를 붙이면 펼친 `Provide` 구현에서도 `deprecated` 경고가 난다. 같은 자리에 `#[allow(deprecated)]`를 함께 적는다.
- `container!`의 구조체와 한 필드에 붙인 속성이 합쳐 문서 약 1,000줄이나 다른 속성 약 120개를 넘으면 재귀 한도에 걸려 컴파일되지 않는다. 쓰는 crate에서 `#![recursion_limit = "256"]`처럼 한도를 올린다.
