---
type: paper
title: "Towards Revealing the Mystery behind Chain of Thought: A Theoretical Perspective"
authors: [Guhao Feng, Bohang Zhang, Yuntian Gu, Haotian Ye, Di He, Liwei Wang]
year: 2023
venue: "NeurIPS 2023 (Camera-ready; Oral Presentation)"
arxiv: "2305.15408"
summary: Proves that bounded-depth log-precision transformers cannot solve arithmetic, equations or grammar membership without chain of thought unless the size grows super-polynomially, and that constant-size transformers generate chains for them.
review: draft
---

## What it shows

- Studies two mathematical tasks over a finite field modulo a prime: evaluating an arithmetic expression (`Arithmetic(n,p)`) and solving a linear system by Gaussian elimination (`Equation(m,p)`), each with its formal chain-of-thought format.
- Theorems 3.1 and 3.2: assuming `TC0` is different from `NC1`, for any prime, any depth and any polynomial bound on the hidden dimension, there is a problem size beyond which no log-precision autoregressive transformer of that depth solves `Arithmetic(n,p)` (resp. `Equation(m,p)`); the barrier is the parallel complexity of the tasks, not their serialized cost, because bounded-depth log-precision transformers of polynomial size sit in `TC0`.
- Theorems 3.3 and 3.4: for any prime, a constant-size autoregressive transformer (hidden size independent of the input, depth 5 for arithmetic and depth 4 for equations, 5 heads per layer) generates the chain-of-thought solution of every instance of `Arithmetic(n,p)` (resp. `Equation(m,p)`), with all parameter values bounded by a polynomial in the input; Remark 3.5 notes this bound lets the construction run in log precision without loss of accuracy.
- Theorem 4.7: for any dynamic program whose state space, inputs, values and answers are polynomially bounded (Assumption 4.2) and whose transition, topological-order and aggregation functions can each be approximated with polynomial efficiency by a constant-size perceptron with GeLU activation (Assumptions 4.3, 4.4, 4.5), a constant-depth, constant-width autoregressive transformer generates the full chain and a correct answer for all inputs up to any length, with polynomially bounded parameters. The assumptions are checked for longest increasing subsequence, edit distance and context-free grammar membership in Section G.1.
- Theorem 4.8: assuming `TC0` is different from `NC1`, there is a context-free language that no log-precision autoregressive transformer of any depth and polynomial hidden dimension solves for all inputs of some length; the general context-free grammar membership problem is `P`-complete, so the contrast with Theorem 4.7 separates what chain of thought adds.
- The mechanism named in the paper: with chain of thought the generated tokens are looped back to the input, so the effective depth of the circuit grows with the length of the chain, beyond `TC0`; constant-size recurrent neural networks cannot solve the same tasks in the same chain-of-thought format (Section F.2).
- Experiments on arithmetic, equations, longest increasing subsequence and edit distance: three-layer transformers trained on chain-of-thought datasets reach near-perfect accuracy at every difficulty level and extrapolate to longer sequences, while transformers trained on direct datasets (intermediate steps removed) perform much worse, especially on equations and as input length grows; a 3-layer model keeps above 95% accuracy on arithmetic with 30% of the training examples missing an intermediate step.

## Limits

The impossibility results are conditional on `TC0` being different from `NC1`, a standard but unproven hardness assumption. The positive results are constructions for idealized autoregressive transformers: the dynamic-programming theorem works in a regression setting where each generated element is the output of the last layer projected to the nearest discrete value and looped back without an embedding layer, not a tokenized model; the assumptions on the transition and ordering functions are what make the construction run, and are checked on the three example problems. The experiments train small transformers (hidden dimension 256, four heads, up to five layers) on synthetic datasets of up to a million examples; they show the constructions are learnable in principle, not that language models learn them. The paper does not address how prompts trigger chain-of-thought generation, how model size affects the ability, or generalization bounds.

## What it is cited for here

- The task-level separation between answering directly and answering with a chain of thought, and the effective-depth account of why the chain helps.