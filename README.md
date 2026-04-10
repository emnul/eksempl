# Dispatch & Fat Pointers in Rust

A focused exploration of **static vs dynamic dispatch**, **trait objects**, and **fat pointers** in Rust. Built while studying how the compiler represents and calls trait-based code.

Inspired by:
Crust of Rust: Dispatch and Fat Pointers — https://www.youtube.com/watch?v=rAl-9HwD858&list=PLqbS7AVVErFiWDOAVrPt7aYmnuuOLYvOa&index=3

---

## Highlights

* **Static dispatch (monomorphization)** via generics and `impl Trait`
* **Dynamic dispatch** with `dyn Trait` and vtables
* **Trait object constraints** (object safety rules)
* **Fat pointers**: data pointer + vtable pointer
* Tradeoffs: **performance vs flexibility vs binary size**

---

## Static Dispatch (Generics)

```rust
fn strlen(s: impl AsRef<str>) -> usize {
    s.as_ref().len()
}
```

```rust
fn strlen2<S: AsRef<str>>(s: S) -> usize {
    s.as_ref().len()
}
```

* Compiler generates **specialized versions per concrete type** (`&str`, `String`, etc.)
* Called **monomorphization**
* Pros:

  * Zero runtime overhead
  * Fully optimized machine code
* Cons:

  * **Larger binaries**
  * Potential **instruction cache pressure**

---

## Dynamic Dispatch (Trait Objects)

```rust
fn bar(h: impl Hei) {
    h.hei();
}
```

Switching to dynamic dispatch:

```rust
fn baz(s: &dyn HeiAsRef) {
    s.hei();
    let s = s.as_ref();
    s.len();
}
```

* `&dyn Trait` = **trait object**
* Enables **heterogeneous collections** and runtime polymorphism
* Trades compile-time specialization for **runtime flexibility**

---

## Fat Pointers

A trait object like `&dyn Hei` is a **fat pointer**:

* **data pointer** → points to the concrete value
* **vtable pointer** → points to method implementations for that type

Each concrete type gets its own **vtable**.

---

## Vtables

* Lookup table of function pointers for a trait implementation
* Created per **(trait, concrete type)** pair
* Used at runtime to resolve method calls

💡 This is what enables dynamic dispatch without knowing the concrete type.

---

## Object Safety Rules

Not all traits can become trait objects.

### ❌ Not allowed:

* Methods with **generic parameters**
* Methods that **return `Self`**

### ✅ Allowed workaround:

```rust
fn weird()
where
    Self: Sized,
{}
```

* Opts the method **out of trait objects**
* Keeps the trait usable as `dyn Trait`

---

## Trait Composition

```rust
pub trait HeiAsRef: Hei + AsRef<str> {}
```

Instead of:

```rust
// &dyn (Hei + AsRef<str>)  // ❌ not allowed
```

* Combines multiple trait bounds into a **single trait object**
* Avoids needing multiple vtables in the type system

---

## Key Tradeoffs

| Approach         | Pros                        | Cons                         |
| ---------------- | --------------------------- | ---------------------------- |
| Static Dispatch  | Fast, inlined, optimized    | Larger binaries              |
| Dynamic Dispatch | Flexible, smaller code size | Runtime indirection (vtable) |

---

## Practical Takeaways

* Use **generics by default** for performance-critical paths
* Use **trait objects** when:

  * You need heterogeneous types
  * You want to reduce code bloat
  * You don’t know types at compile time
* Be mindful of **object safety** when designing traits

---

## Subtle Details

* `Box<dyn Trait>` works because `Box<T>` supports `?Sized`
* Each additional trait in a trait object implies more complexity (and conceptually more vtables)
* Debug builds include **extra symbols**, increasing binary size

---

## Why This Matters

Understanding dispatch is the difference between:

* writing Rust that *works*
  vs
* writing Rust that is **predictable, performant, and scalable**

If you can explain when to use `impl Trait` vs `dyn Trait`, you’re operating at a **systems-level understanding** of Rust.

---

## Next

* Benchmark static vs dynamic dispatch
* Inspect generated assembly (`cargo asm`)
* Explore `Arc<dyn Trait>` and thread-safe trait objects
* Study how async/await uses dynamic dispatch under the hood

