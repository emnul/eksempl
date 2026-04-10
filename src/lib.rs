// The compiler will create copies of this fn at compile time that handle the &str and String
// in the respective fn signatures via monomorphization. One downside of monomorphization
// is it increases the size of your binary. Additionally, it could degrade CPU instruction cache efficiency since
// each generated function corresponds to seperate regions of memory at the machine code level.
fn strlen(s: impl AsRef<str>) -> usize {
    s.as_ref().len()
}

// We can create a Box of a dyn Trait because Box doesn't require its types to be sized
// struct Box<T: ?Sized> {/* */}

fn strlen2<S>(s: S) -> usize
where
    S: AsRef<str>,
{
    s.as_ref().len()
}

// We can disallow a Trait from being used as a trait object by adding `where Self: Sized` to the trait.
// Often used for backwards compatibility reasons if you know that you might add non-object safe methods later
pub trait Hei {
    fn hei(&self);

    // Trait objects cant have generic methods. Not object safe
    //fn bye<T>(a: T);
    //
    // Trait objects also cant have methods that return Self
    // fn bye(&self) -> Self;

    // Here we opt out of the vtable. It's not callable through a trait object because of the Sized
    // trait
    fn weird()
    where
        Self: Sized,
    {
    }
}

impl Hei for &str {
    fn hei(&self) {
        println!("hei {}", self);
    }
}

pub trait HeiAsRef: Hei + AsRef<str> {}

// Here we require a 3 wide pointer. For each additional Trait that we require we need a new vtable.
// The size of the reference grows with the # of distinct Traits that trait object requires. We can
// get around this by defining a `trait HeiAsRef: Hei + AsRef<str> {}`
// fn baz(s: &dyn (Hei + AsRef<str>)) {
fn baz(s: &dyn HeiAsRef) {
    s.hei();
    let s = s.as_ref();
    s.len();
}

fn bar(h: impl Hei) {
    // Q: How does the compiler know how to generate the machine code here
    // without knowing the type of `h`?
    //
    // A: It generates a bar_str(h: &str) implementation under the hood. Static dispatch
    //
    // Q: What if we don't want to generate a bunch of different copies of the hei method? Or maybe
    // have a collection of elements that don't have same type but all types impl Hei?
    //
    // A: We use dynamic dispatch via a`&dyn Trait` trait object. One downside is that you erase
    // all knowledge of what the concrete type was.
    // Pointers to trait objects store a pointer to both the concrete implementing type
    // and a vtable for the referenced trait.
    //
    // A vtable is a data structure that contains pointers to each of the methods for the trait for
    // the type. A vtable is constructed for each concrete type turned into a trait object.
    //
    //
    h.hei();
}

fn foo() {
    // here we demonstrate the flexibility of generics
    strlen("hello world"); // &'static str
    strlen(String::from("hei verden")); // String: AsRef<str>
}

// MISC Notes:
//
// Rust builds in Debug symbols in its binaries which could lead to larger binaries if they're
// not stripped
