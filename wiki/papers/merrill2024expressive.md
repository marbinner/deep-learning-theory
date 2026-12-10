---
type: paper
title: "The Expressive Power of Transformers with Chain of Thought"
authors: [William Merrill, Ashish Sabharwal]
year: 2024
venue: "International Conference on Learning Representations (ICLR 2024)"
arxiv: "2310.07923"
summary: "Characterizes the languages a decoder-only transformer recognizes when it emits t(n) intermediate tokens before answering: log steps stay within L, linear steps recognize every regular language, and polynomial steps recognize exactly P."
review: draft
---

## What it shows

- Defines `CoT(t(n))`, the set of languages a decoder-only transformer recognizes when it consumes the input and then emits $t(n)$ intermediate tokens, each fed back as input, before answering; the transformers are log-precision, and the lower-bound constructions use saturated attention, strict causal masking and projected pre-norm.
- Theorem 1: for every regular language there is a decoder-only projected pre-norm transformer with strict causal saturated attention, with or without positional encodings, that checks membership of the begin-of-sequence token followed by $x$ in $|x| + 1$ decoding steps; the construction simulates one step of a finite automaton per decoding step with a layer-norm hash.
- Theorem 2: a transformer with $t(n)$ decoding steps simulates a Turing machine that runs $t(n)$ steps (at most polynomial) and then writes its output; Corollary 2.1 states that every language decidable in time $t(n)$ is in `CoT(t(n))`.
- Theorem 3: `CoT(t(n))` is contained in `TTIME(n^2 + t(n)^2)`, by simulating the transformer on a multitape Turing machine. Theorem 4: `CoT(t(n))` is contained in `SPACE(t(n) + log n)`, by storing a buffer of the generated tokens and simulating one log-precision forward pass in logarithmic space.
- The three regimes: with $t(n)$ logarithmic in the input length the upper bound simplifies to `SPACE(t(n)) = L`, so logarithmic steps do not let a transformer solve directed graph connectivity, Horn formula satisfiability or other NL- or P-complete problems, and the paper finds no concrete problem where they help; with $t(n)$ linear the transformer recognizes all regular languages (Theorem 1, conditionally separated from `TC0`) and stays within the context-sensitive languages; with polynomial steps the two bounds give `P` exactly, the first exact characterization of a transformer class by standard complexity classes.
- The lower bounds do not imply learnability: the paper states that a transformer is not guaranteed to learn to use intermediate steps effectively, and leaves the learning-theoretic question open.

## Limits

The results are about expressiveness, not learning: they say what some idealized transformer can compute, not what training finds. The lower-bound constructions rely on idealizations the paper names: saturated attention (all attention scores are $0$ or the reciprocal of the source's `v`), strict causal masking (position $i$ sees tokens up to $i-1$ but not itself), and projected pre-norm (a linear projection before each layer-norm, a slight generalization of standard pre-norm that the paper conjectures could be built into practice). The separation of linear from no steps is conditional on `TC0` being different from `NC1`, and the exact characterization of polynomial steps is stated for generalized pre-norm. No experiment is run. The gap between the time lower bound and the space upper bound is left open, as is whether any concrete problem separates logarithmic from linear steps.

## What it is cited for here

- The complexity-class characterization of chain of thought by the number of intermediate steps, and the caution that expressiveness is not learnability.