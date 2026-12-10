---
type: paper
title: "The Expressive Power of Transformers with Chain of Thought"
authors: [William Merrill, Ashish Sabharwal]
year: 2024
venue: "International Conference on Learning Representations (ICLR) 2024"
arxiv: "2310.07923"
summary: Characterizes the languages recognized by log-precision transformer decoders that emit t(n) intermediate tokens before answering, placing them between TIME(t(n)) and SPACE(t(n) + log n) and reaching exactly P with polynomially many steps.
review: draft
---

## What it shows

- The languages recognized by a log-precision transformer decoder with $t(n)$ decoding steps satisfy `\mathsf{TIME}(t(n)) \subseteq \mathsf{CoT}(t(n)) \subseteq \mathsf{SPACE}(t(n)+\log n) \subseteq \widetilde{\mathsf{TIME}}(t(n)^2+n^2)` (Equation 1): the lower bound needs strict causal saturated attention and projected pre-norm, the upper bounds hold without them.
- A decoder-only transformer with projected pre-norm and strict causal saturated attention recognizes every regular language in $|x|+1$ decoding steps (Theorem 1), and simulates any Turing machine that runs $t(n)$ steps in $t(n)$ decoding steps plus the length of the machine's output (Theorem 2), so `\mathsf{TIME}(t(n)) \subseteq \mathsf{CoT}(t(n))` (Corollary 2.1).
- Logarithmic steps add little: with $t(n) = \Theta(\log n)$ the recognized languages stay in log space. Linear steps ($t(n) = \Theta(n)$) add a clear new ability under standard complexity conjectures — recognizing all regular languages — while keeping the transformer within the context-sensitive languages.
- With a polynomial number of steps, log-precision transformer decoders recognize exactly the class `\mathsf{P}` (the lower bound construction uses strict causal saturated attention and projected pre-norm): the first exact characterization of a class of transformers by a standard complexity class.
- The constructions use a layer-norm hash to compare values and store tape "diffs", and work with or without positional encodings.

## Limits

- Expressive power is not learnability: the paper says its results say nothing about whether the constructions are findable by training (Section 5).
- The lower bounds assume idealized architecture: saturated attention, strict causal masking (viewing positions up to $i-1$ but not $i$) and projected pre-norm, a slight generalization of standard pre-norm.
- The characterizations are for log-precision transformers — $O(\log(n+t(n)))$ bits per value — and for decision problems over formal languages, not for generated text.
- The placement of log-space and context-sensitive languages in the picture rests on standard conjectures, for instance that context-free languages need more than $n^2$ time up to log factors; some regions of the paper's summary figure are not known to be non-empty.
