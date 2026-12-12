---
type: result
summary: "Any single-tape Turing machine running t(n) steps in s(n) space is simulated by a constant bit-size transformer with a window of O(s(n)) tokens in O(t(n)·s(n)) decoding steps."
rigor: proved
kind: theorem
provenance: published
source: "[[liwang2025constantbitsize]]"
locator: "Theorem 4; Section 1.1; Remark 4"
assumes: ["[[Transformer of constant bit size]]", "[[Intermediate decoding steps]]"]
uses: ["[[Context window length]]"]
independent-of: [data, target, initialization, objective, algorithm]
shows: ["[[Turing-machine simulation]]"]
architectures: ["[[Transformers]]"]
about: ["[[Turing completeness of transformers]]"]
review: draft
---

Let a single-tape Turing machine run $t(n)$ steps on inputs of length $n$ and use $s(n)$ tape cells. Then there is a decoder-only transformer of constant bit size — [[Transformer of constant bit size|fixed precision and a fixed number of parameters]] — whose [[Context window length|context window]] is $O(s(n))$ tokens, that on input $x$ emits $O(t(n)\cdot s(n))$ intermediate tokens before outputting the machine's answer. The transformer has one decoder layer, one attention head and hardmax attention; the queue of a Post machine that simulates the Turing machine is the context window, kept at exactly $s(n)$ tokens by padding the input with copies of a special symbol, and each decoding step slides the window by one token and implements one transition of the machine. Applying the construction to a universal Turing machine, one constant bit-size transformer computes any computable function when the description of the relevant machine is loaded in the prompt. The simulation is uniform in the window (Section 1.1 of the source): to handle longer inputs only the relative positional encoding changes, by an explicit formula, and no other parameter changes (Remark 4). The construction is the source's own reading of Problem 1 of its Section 1 — whether the bit size of a transformer must grow to handle longer inputs — answered in the negative.

```quote
Let $\mathsf{TM}$ be a single-tape Turing machine that, on input $x\in\{0,1\}^{n}$, uses at most $s(n)$ space and runs for at most $t(n)$ steps. There exists a constant bit-size transformer with a context window of length $O(s(n))$ that, on input $x$, takes $O(t(n)\cdot s(n))$ CoT steps and then outputs $\mathsf{TM}(x)$.
```

> [!notation]
> - $s(n)$ — the space bound: the number of tape cells the simulated Turing machine uses on inputs of length `n`, and the order of the transformer's context window that simulates it; the wiki reserves $n$ for the number of training examples, so the input length is written `n` here.

## Proof

Theorem 4 of [[liwang2025constantbitsize]], proved in its Section 3. The proof goes through a Post machine, an automaton with a queue: Theorem 2 of the source turns the Turing machine into an equivalent Post machine that runs in $O(t(n)\cdot s(n))$ time with an $s(n)$-size queue, and the transformer's construction maps the queue onto the context window — the oldest token is the front of the queue, the newest is the rear — with the vocabulary holding a tape symbol together with the machine's state. One decoder layer and one head retrieve the oldest token through a relative positional encoding and the current state from the current token, and the feed-forward network implements the transition function; an induction over the decoding steps shows the emitted token sequence is exactly the execution log of the Post machine.

## Remarks

- The construction uses hardmax attention, which the source adopts as a realistic abstraction of softmax; Remark 5 of the source explains that the one-hot attention input is what keeps the precision constant, and that earlier Turing-completeness proofs need either growing precision or a growing embedding dimension.
- The relative positional encoding is nonstandard and depends on the assumed space upper bound; the source leaves open whether a standard encoding can replace it or whether the bound can be inferred automatically (Section 4).
- The cost is $O(t(n)\cdot s(n))$ decoding steps, which the source calls potentially prohibitive for practice (Section 4).
- The result is about expressiveness: the source states that whether standard training learns such behavior is an open problem (Section 4). It says nothing about what a trained transformer computes.
- The window must be at least as long as the input, and the source reads it as the minimal resource that scales with the input: the precision and the parameter count need not grow (Section 1.1).
