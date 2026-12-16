//! Ids for the elements that have to point at each other (a label and its field, a tab and its panel).
//!
//! By default every generated id is unique for the life of the process, so two
//! pieces rendered at different times can share a page. Inside [`scope`] the
//! numbering restarts, which makes the HTML of a whole page identical from one
//! render to the next: good for caching and for tests.

use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering};

static NEXT: AtomicU32 = AtomicU32::new(1);

thread_local! {
    static SCOPED: Cell<Option<u32>> = const { Cell::new(None) };
}

/// A fresh id such as `lg-12`.
pub fn next() -> String {
    let n = SCOPED.with(|s| match s.get() {
        Some(n) => {
            s.set(Some(n + 1));
            n
        }
        None => NEXT.fetch_add(1, Ordering::Relaxed),
    });
    format!("lg-{n}")
}

/// Runs `render` with id numbering restarted at 1, so the same page always gets the same ids.
///
/// Wrap the rendering of one whole page in it. Ids made inside two different
/// scopes repeat, so do not put the results on the same page.
///
/// ```
/// use logosid_ui::{ids, prelude::*};
///
/// let page = || ids::scope(|| Field::new("Email", Input::new().name("email")).render());
/// assert_eq!(page(), page());
/// ```
pub fn scope<R>(render: impl FnOnce() -> R) -> R {
    struct Restore(Option<u32>);
    impl Drop for Restore {
        fn drop(&mut self) {
            SCOPED.with(|s| s.set(self.0));
        }
    }
    let _restore = Restore(SCOPED.with(|s| s.replace(Some(1))));
    render()
}

#[cfg(test)]
mod tests {
    #[test]
    fn scoped_ids_repeat() {
        let a = super::scope(|| (super::next(), super::next()));
        let b = super::scope(|| (super::next(), super::next()));
        assert_eq!(a, ("lg-1".to_string(), "lg-2".to_string()));
        assert_eq!(a, b);
        assert_ne!(super::next(), super::next());
    }
}
