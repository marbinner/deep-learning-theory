---
type: concept
summary: "How emitting intermediate tokens enlarges the class of problems a fixed-depth transformer can solve."
home:
  - "[[Expressivity]]"
  - "[[Scale and emergence]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: established
review: draft
---

> [!claim]
> A fixed-depth decoder-only transformer that emits intermediate tokens before answering can solve problems that, under standard conjectures of complexity theory, no fixed-depth transformer that answers immediately can, and the number of intermediate tokens decides how much more: logarithmic steps buy almost nothing, linear steps reach every regular language, and polynomial steps reach exactly the problems solvable in polynomial time.

**Chain-of-thought expressivity** is the body of results that measure what a transformer gains, in the problems it can solve, by generating intermediate tokens before its answer. The phenomenon it explains was first measured, not proved: [[wei2022chain]] found that prompting a large language model with exemplars that carry intermediate reasoning steps lifts accuracy on arithmetic, commonsense and symbolic benchmarks, that the lift appears only at large model scale, and that two ablations matter — prompting for a sequence of dots performs like the baseline, and a chain written after the answer performs like the baseline. The theory pages assemble the explanation in the language of complexity theory. A constant-depth transformer that answers immediately is a shallow circuit and confined to a small parallel class: `TC0` with log precision and no exponent bits, `AC0` with constant bits ([[li2024chain]], Theorems 3.1 and 3.2, Section 3.3). Emitting tokens one at a time, each read by the next step, lifts this confinement: the effective depth of the computation grows with the chain ([[feng2023revealing]], Section 3.2), and the class of solvable problems grows with the number of steps, from `L` at logarithmic steps to exactly `P` at polynomial steps ([[merrill2024expressive]], Sections 1 and 4). The page states the formal results, the experiments behind them, and what they do not say.

```figure
id: chain-of-thought-writes-its-step-back
title: Each emitted token is read by the next step and written back as input
about: The chain of thought that the definition [[Chain of thought]] gives, and the simulation that [[Chain of thought simulates circuits of its size]] builds. The line under the box is the input the transformer reads: the string *x*, then the tokens it emits, each one an intermediate step and the last the answer. The box is the one transformer, of fixed depth, that reads that input at every step. The three paths above the line are one step of the chain, drawn three times: it reads the token emitted at the step before it and writes its own value back as the next input token, where the step after reads it. The article's Intuition says that this is what makes the computation as deep as the chain is long, and the proof sketch that the result quotes says that writing each value back as input is what resets the depth of the intermediate computation.
frame: 0 .. 24 | 0 .. 8
let: y = 2.8
let: k = 2.2
box: (0.5, 1.2) (23.5, 7.5) | the transformer of fixed depth | above
dot: (2, y) | *x* | grey below
dot: (10, y) | | grey below
dot: (18, y) | the answer | grey below
arrow: (2, y) (10, y) | one step | grey
arrow: (10, y) (18, y) | one step | grey
arrow: (4, y) (5.5, y + k) | reads it | grey left
arrow: (5.5, y + k) (7, y + k) | | grey
arrow: (7, y + k) (10, y) | | grey
arrow: (12, y) (13.5, y + k) | written back | grey left
arrow: (13.5, y + k) (15, y + k) | | grey
arrow: (15, y + k) (18, y) | | grey
```

## Intuition

Without intermediate tokens, a decoder-only transformer is one feed-forward computation over the input: its depth is the number of layers, a constant, and everything it computes is a constant-depth circuit of the input. Problems whose solution unfolds in a sequence of dependent steps — the state of an automaton after each token, the value of each gate of a circuit, each line of a derivation — have no constant-depth solution; this is the content of the impossibility results, and the barrier is parallel complexity, not the length of the input ([[feng2023revealing]], Theorems 3.1, 3.2 and 4.8).

Chain of thought changes the shape of the computation. Each emitted token is fed back as input, so the next step reads it: the transformer is one small machine run many times, and the state it carries lives in the tokens it has written. The dependency between output tokens makes the circuit that computes the answer as deep as the chain is long, which is why [[feng2023revealing]] call it the effective depth. The two ablations of [[wei2022chain]] mark what does the work. Dots only give the model many steps but nothing to read, and [[li2024chain]] explain this ablation with the reset argument: with no values written back to the input, the depth of the intermediate computation is not reset (Section 3.4). A chain after the answer performs like the baseline, and [[wei2022chain]] read that as saying the sequential reasoning is useful for reasons beyond activating knowledge (Section 3.3); the source gives no reset account of it. [[merrill2024expressive]] locate the added power in simulating recurrence: the core challenge in simulating an automaton is recurrence, which cannot be done without decoding steps, and a linear number of decoding steps allows it (Section 3.2). The paper leaves the strict separation between logarithmic and linear steps as future work.

## The smallest model that shows it

The first concrete language that [[li2024chain]] show a separation on is the word problem of the permutation group on five elements, the language of sequences of permutations whose composition is the identity: given $n$ permutations, decide whether their composition is the identity. It is a regular language, so by [[Linear chain of thought recognizes every regular language]] and [[Chain of thought simulates circuits of its size]] a constant-depth transformer with $O(\log n)$ embedding and $n$ steps of chain of thought solves it; and assuming `TC0` is a strict subset of `NC1`, no constant-depth log-precision transformer of polynomial embedding size and fixed point arithmetic — no exponent bits — without chain of thought solves it, because the word problem is `NC1`-complete and such transformers sit in `TC0` (Theorems 3.2 and 3.5); whether the class with log exponent bits solves it the paper leaves open (Section 3.3). The gain itself is not confined to this language: Corollary 3.4 puts every regular language in `CoT[n, log n, 1]`, and [[Linear chain of thought recognizes every regular language]] is a conditional separation for all of them at once. The same paper measures it: transformers trained on permutation composition reach high accuracy only with chain of thought, and without it stay near the chance level of guessing one of the five answers ([[li2024chain]], Section 4, Figure 3). Across the three serial problems the improvement with chain of thought is largest at small depth ([[li2024chain]], Section 4).

At the level of whole tasks, the smallest demonstrations are the two arithmetic tasks of [[feng2023revealing]]: evaluating an arithmetic expression and solving a linear system by Gaussian elimination. Bounded-depth log-precision transformers of polynomial size cannot do either without chain of thought unless the size grows super-polynomially (Theorems 3.1 and 3.2, assuming `TC0` is different from `NC1`), yet a transformer of constant hidden size, depth 5 for arithmetic and depth 4 for equations, generates the full chain of thought for every instance (Theorems 3.3 and 3.4). Three-layer transformers trained on such chains reach near-perfect accuracy at every difficulty, which [[feng2023revealing]] read as consistent with Theorems 3.3 and 3.4 ([[Chain of thought beats direct prediction on serial tasks in experiments]], Section 5).

## Formal statement

The setting is a decoder-only transformer of fixed depth reading a string of length $n$ over a finite alphabet, emitting $t(n)$ intermediate tokens before answering ([[Chain of thought]]). The class of languages it recognizes with $t(n)$ steps is written `CoT(t(n))` in [[merrill2024expressive]] and `CoT[T(n), d(n), s(n), e(n)]` in [[li2024chain]], which also records the precision (bits $s(n)$, exponent bits `e(n)`) and the embedding size $d(n)$; the class of [[li2024chain]] is non-uniform, a transformer per input length. The results below are expressiveness results: they say what some idealized transformer computes, not what training finds.

**What steps buy.** Linear steps recognize every regular language, and Turing-machine simulation puts every problem of time $t(n)$ inside the class:

![[Linear chain of thought recognizes every regular language]]

![[Chain of thought simulates circuits of its size]]

The two upper bounds of [[merrill2024expressive]] (Theorems 3 and 4) confine the class: `CoT(t(n))` is contained in `SPACE(t(n) + log n)` and in `TTIME(n^2 + t(n)^2)`. Read together with the lower bounds, the number of steps sorts the regimes: logarithmic steps stay within `L` and the authors have not identified a concrete problem where they help; linear steps recognize all regular languages, conditionally separated from the power of no steps, and stay within the context-sensitive languages; polynomial steps with generalized pre-norm recognize exactly `P`, the first exact characterization of a transformer class by standard complexity classes. The separations that are not unconditional rest on standard hardness assumptions: `TC0` different from `NC1` for the regular-language and task separations, `TC0` a strict subset of `P/poly` for the strictness of the circuit-simulation result over transformers without chain of thought.

**Why the chain helps, in one sentence from each source.** The effective depth of the computation is proportional to the length of the chain, because generated tokens are looped back to the input ([[feng2023revealing]], Section 3.2); writing the output back as input resets the depth of the intermediate computation, which is why dots-only prompting does not help ([[li2024chain]], Section 3.4, reading [[wei2022chain]]); and a linear number of steps is what allows simulating recurrence, which cannot be done with no decoding steps at all ([[merrill2024expressive]], Section 3.2).

## Evidence and limits

The experiments are measurements on small synthetic models, and they agree with the constructions. [[feng2023revealing]] train transformers with hidden dimension 256 on arithmetic, equations, longest increasing subsequence and edit distance: three-layer models trained on chains reach near-perfect accuracy at every difficulty and extrapolate to longer inputs, while direct training performs much worse even at larger depths, and its accuracy drops as the input length grows; on arithmetic trained on data in which 30% of the intermediate steps are omitted and a further 30% of the remaining steps are single-token corrupted, the three-layer chain-of-thought model still reaches 95.8% accuracy ([[feng2023revealing]], Appendix I, Table 1). [[li2024chain]] train from scratch on fresh synthetic data for modular addition, permutation composition, iterated squaring and the circuit value problem: the three serial problems improve dramatically with chain of thought, especially at low depth, while modular addition, which lies in `TC0`, does not need it. The hint setting of [[li2024chain]] — the chain given as labels on earlier tokens rather than generated — separates the extra supervision from the extra computation, and the chain still wins on the serial problems. At the level of prompting, [[wei2022chain]] measure the phenomenon on language models up to 540B parameters: the gains are emergent in scale, largest for the largest model on GSM8K, the dataset with the lowest baseline, and nearly absent on the easiest one-step subset, robust to annotators and exemplar order, and the two ablations that remove the content of the chain (dots only, chain after the answer) perform about the same as the baseline.

The limits are the ones the sources state. Every expressiveness result is about idealized transformers: saturated or strict-causal attention, projected pre-norm, non-uniformity, rounding conventions, finite fields in place of real arithmetic ([[merrill2024expressive]], Section 2.1; [[li2024chain]], Sections 3.1 and 3.2; [[feng2023revealing]], Section 3.1). The separations are conditional on unproven hardness assumptions. No result says that a trained model learns to use its chain: [[merrill2024expressive]] state that their lower bounds do not directly imply learnability and leave the learning-theoretic question open; the experiments in [[feng2023revealing]] and [[li2024chain]] show learnability on synthetic tasks, not on language. How a prompt triggers chain generation, how model size shapes the ability, and generalization from chains are left open by [[feng2023revealing]] (Section 7). The experiment this page reports, [[Chain of thought beats direct prediction on serial tasks in experiments]], trains small transformers on synthetic tasks and does not measure the language models of the prompting studies; and the chain accuracy in [[li2024chain]] is a lower bound on the ideal autoregressive metric.

## Relation to other ideas

- [[Expressivity of transformers]] is the sibling page: what a transformer computes without intermediate tokens, and the limits set by depth and precision. The results above are the continuation of that story with the step count as a second resource.
- [[Chain of thought]] fixes the decoding procedure the page measures, and [[CoT complexity class]] the class [[li2024chain]] characterizes.
- [[Emergent capabilities]] and [[Neural scaling laws]]: the prompting gains of [[wei2022chain]] appear only at large scale, which is the question of emergence; the expressiveness results say nothing about scale, since an idealized transformer of any fixed depth already has the full power of its step count.
- [[In-context learning]]: chain of thought is a decoding procedure on a single input, not learning from examples in the prompt, although the two are combined in practice; the in-context results of this wiki concern what a forward pass computes on examples placed in its input.
- [[Computational power of recurrent networks]]: [[feng2023revealing]] show that a log-precision RNN of constant layers generates the chain of thought of their arithmetic and equation tasks only with hidden dimension $\Omega(n/\log n)$ and $\Omega(n^{2}/\log n)$ (Theorem F.1, Section F.2), so the chain is not within reach of every constant-size architecture.