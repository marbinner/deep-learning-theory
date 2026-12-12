---
type: result
summary: "One finite-size decoder-only transformer computes every computable function under prompting: a finite prompt encodes the function as a two-tape Post-Turing machine the transformer executes."
rigor: proved
kind: theorem
provenance: published
source: "[[qiu2025ask]]"
locator: "Theorem 3.1, with Corollaries 4.5 and 4.7"
assumes: ["[[Intermediate decoding steps]]"]
independent-of: [data, target, initialization, objective, algorithm]
shows: ["[[Turing-machine simulation]]"]
architectures: ["[[Transformers]]"]
about: ["[[Turing completeness of transformers]]"]
review: draft
---

There exist a finite alphabet, a finite-size decoder-only transformer, and coding schemes that tokenize the input and read the answer out of the generation, with which prompting is Turing complete: for every computable function there is a finite prompt, independent of the input, such that autoregressive generation following the prompt computes the function, and the readout of the generation is its value (Theorem 3.1). The transformer, the alphabet and the two coding schemes are independent of the function, and the input can be arbitrarily long; the function is encoded in the prompt as a two-tape Post-Turing machine over a 23-token alphabet, and the transformer executes the instruction sequence through its chain-of-thought steps, recording each execution step as tokens. The construction computes any `TIME(t(n))` function within `O(t(n) log t(n))` chain-of-thought steps (Corollary 4.5) and any `TIME(t(n))` function within `O(log(n + t(n)))` bits of precision, and decides any language in `\mathsf{P}` within `O(\log n)` bits of precision (Corollary 4.7). The logarithmic slowdown over the class of all transformers is because one finite machine simulates only a finite number of tapes.

```quote
There exist a finite alphabet $\varSigma$, a finite-size decoder-only Transformer $\varGamma:\varSigma^{+}\to\varSigma$, and coding schemes $\operatorname{tokenize}:\{\mathtt{0},\mathtt{1}\}^{*}\to\varSigma^{*}$ and $\operatorname{readout}:\varSigma^{*}\to\{\mathtt{0},\mathtt{1}\}^{*}$ with which prompting is Turing-complete: for every computable function $\varphi:\operatorname{dom}\varphi\to\{\mathtt{0},\mathtt{1}\}^{*}$ [...] there exists a prompt $\boldsymbol{\pi}_{\varphi}\in\varSigma^{+}$ such that for every input $\boldsymbol{x}\in\operatorname{dom}\varphi$, [...] $\operatorname{readout}(\operatorname{generate}_{\varGamma}(\boldsymbol{\pi}_{\varphi}\cdot\operatorname{tokenize}(\boldsymbol{x})))=\varphi(\boldsymbol{x})$. [...] Here, $\varSigma,\varGamma,\operatorname{tokenize},\operatorname{readout}$ are independent of $\varphi$; $\boldsymbol{\pi}_{\varphi}$ is independent of $\boldsymbol{x}$; for any input $\boldsymbol{x}\in\{\mathtt{0},\mathtt{1}\}^{*}$, $\operatorname{tokenize}$ and $\operatorname{readout}$ run in $\mathrm{O}(|\boldsymbol{x}|)$ and $\mathrm{O}(|\varphi(\boldsymbol{x})|)$ time on a RAM, respectively.
```

## Proof

Theorem 3.1 of [[qiu2025ask]], proved constructively in its Sections 3 and 4 and Appendix B. The prompt holds the instruction sequence of a two-tape Post-Turing machine that computes the function, with the go-to targets written in unary relative to the current instruction; the transformer — a decoder-only transformer with hardmax attention, ReLU feed-forward networks, layer normalization and causal attention — executes the instructions through its chain-of-thought steps: Boolean algebra is implemented by ReLU, equality checks by layer normalization, and the retrieval of the earliest position satisfying a condition by causal attention, with the positional-encoding term `p_i` of Equation 23 in the query and key separating the matching positions from the non-matching ones. The complexity bounds come from Theorem 4.1 (any `TIME(t(n))` function is computed by a two-tape Post-Turing machine within `O(t(n) log t(n))` steps, through the Hennie-Stearns simulation), Lemma 4.4 and Corollaries 4.5 and 4.7.

## Remarks

- The construction uses hardmax attention; the paper's own concluding remarks say real-world transformers use softmax and that using hardmax instead is a limitation of the area (Appendix D).
- Every arithmetic computation is assumed exact (footnote of Theorem 3.1).
- The result is a statement about one constructed transformer and the prompts for it, not about trained models: the paper proves expressiveness and says nothing about whether training finds such behavior.
- The paper argues the result is not trivial: the transformer cannot memorize all functions (finitely many finite-bit parameters, infinitely many functions), the prompt cannot hold the answers for all inputs, and the tokenize and readout maps run in linear time, so by the time hierarchy theorem the computation cannot be moved into them (Section 3).
