---
type: paper
title: "Constant Bit-size Transformers Are Turing Complete"
authors: [Qian Li, Yuyi Wang]
year: 2025
venue: "Advances in Neural Information Processing Systems (NeurIPS 2025)"
arxiv: "2506.12027"
summary: Proves that a transformer of constant bit size with a context window of length s(n) recognizes exactly the problems solvable in space s(n), so a fixed-size model simulates any Turing machine on long enough inputs.
review: draft
---

## What it shows

- The main theorem (Theorem 1): for any non-decreasing `s(n) >= n`, the class `WINDOW[s(n)]` of decision problems solvable by a constant bit-size transformer with a context window of length `O(s(n))` equals `SPACE[s(n)]`; in particular `WINDOW[poly(n)] = PSPACE`. The upper bound is Theorem 3 and the construction is Theorem 4.
- A single-tape Turing machine that runs `t(n)` steps and uses `s(n)` space is simulated by a constant bit-size transformer with window `O(s(n))` in `O(t(n)·s(n))` chain-of-thought steps (Theorem 4): the simulation goes through a Post machine, an automaton with a queue, whose queue is the context window, kept at exactly `s(n)` tokens by padding the input with copies of a special symbol.
- The transformer of the construction has one decoder layer, one head, hardmax attention, ReLU feed-forward layers, no layer normalization, and a relative positional encoding; its parameters and precision are a constant of the input length (Section 2.3, Theorem 4).
- To handle longer inputs only the relative positional encoding changes; all other parameters stay (Remark 4). The construction uses nonstandard relative positional encodings that depend on the space bound (Section 4).
- Via the universal Turing machine, one constant bit-size transformer computes any computable function when the description of the relevant machine is in the prompt (Section 1.1), and Remark 1 extends this to simulating Levin's universal search.

## Limits

- The construction uses hardmax attention, a realistic abstraction of softmax that the paper adopts following prior work; Remark 5 notes that hardmax keeps the attention distribution one-hot, which is what holds the precision constant. The paper leaves learnability open: whether standard training learns such behavior is stated as an open problem (Section 4).
- The simulation costs `O(t(n)·s(n))` chain-of-thought steps per machine run, which the paper calls potentially prohibitive (Section 4).
- The positional encoding is nonstandard, depends on the assumed space upper bound, and it is open whether it can be replaced by standard encodings or whether the bound can be inferred automatically (Section 4).
- The characterizations are for decision problems and decision-problem outputs over formal languages, on inputs of arbitrary length, not for generated text.
