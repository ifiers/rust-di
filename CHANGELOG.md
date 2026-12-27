# Changelog

버전 규칙은 [README](README.md#버전-규칙)에 있다.

## 0.1.0

첫 버전. 싱글턴 컨테이너를 선언하는 `container!`와 꺼내기 트레이트 `Provide`.

알려진 문제:

- `container!`의 구조체나 필드에 붙인 조건을 `#[cfg_attr(.., cfg(..))]`로 감싸거나 다른 매크로가 `$meta:meta`로 받아 넘기면 `Provide` 구현에 걸리지 않아, 조건이 꺼진 빌드가 컴파일되지 않는다. `#[cfg(..)]`로 바로 적고, 넘기는 매크로는 속성을 `tt`로 받는다.
