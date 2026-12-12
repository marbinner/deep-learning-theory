---
type: definition
kind: quantity
summary: "The number of tokens the transformer reads when generating each next token: the length of the context window, which may grow with the input length."
source: "[[liwang2025constantbitsize]]"
locator: "Section 2.3 and Definition 1"
architectures: ["[[Transformers]]"]
review: draft
---

The **context window length** $M$ of a decoder-only transformer is the number of most recent tokens on which the generation of each next token depends. It is a resource of the architecture, measured in tokens: a transformer whose generation depends only on the last $M$ tokens has context window length $M$. The source writes the window length as a function of the input length and defines the class `WINDOW[s(n)]` of decision problems a constant bit-size transformer with a window of order `s(n)` solves (Definition 1); this note quotes the source's `s(n)` as code, because the wiki reserves $n$ for the number of training examples.

```quote
We say that a transformer operates with a context window of length $s$ if the generation of $v_{i+1}$ depends only on the last $s$ tokens $v_{i-s+1},\cdots,v_{i}$. [...] We define $\mathsf{WINDOW}[s(n)]$ as complexity class consisting of the problems $\{0,1\}^{*}\rightarrow\{0,1\}$ that can be solved by a constant bit-size transformer with context window of length $O(s(n))$ on inputs of length $n$.
```

> [!notation]
> - $M$ — the context window length of a transformer, in tokens: the number of most recent tokens its generation reads; the source writes the window length of a problem as a function of the input length, `s(n)`.

## Remarks

- In the construction of [[liwang2025constantbitsize]] the context window is the queue of the Post machine the transformer simulates: each decoding step the oldest token leaves the window and a new one is appended, and the queue, and with it the window, is kept at exactly `s(n)` tokens by padding the input.
- The window must be at least as long as the input for the input to be readable at all; [[liwang2025constantbitsize]] make this the minimal resource that scales with the input (Section 1.1).
- The context window length is not the number of decoding steps, on the two definitions the source gives: the window is the number of most recent tokens the generation of the next token reads, and the CoT length is the number of steps the transformer emits before it answers. In the construction of [[liwang2025constantbitsize]] the window slides — the oldest token leaves as a new one is emitted — so the window stays at `s(n)` tokens while the number of CoT steps grows with the running time of the machine.
