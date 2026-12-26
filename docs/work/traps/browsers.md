# traps in css and browsers

- a browser applies the `xml-stylesheet` of a feed only when it is sent as xml. as `application/atom+xml` chromium shows the source and firefox saves it.
- `css!` goes through rust's tokenizer: write `1.25 em` with a space, and avoid colours like `#24211e`, which it reads as a broken float. change the last digit.
- chromium aligns a cell of mathml by `justify-items`, firefox by `text-align`. say both.
- chromium stretches every `<mo>` that may stretch, and raises a prime inside `<msup>` twice. say `stretchy="false"`, and put primes beside.
- browsers widen an accent only from the combining character (`U+0302`, not `^`).
