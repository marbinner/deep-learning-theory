---
type: result
summary: "A gated convolution with data-independent filters solves multi-query associative recall with a number of parameters linear in the sequence length times the logarithm of the vocabulary, in poly-logarithmically many layers."
rigor: proved
kind: theorem
provenance: published
source: "[[arora2023zoology]]"
locator: "Theorem 4.4"
assumes: ["[[A gated convolution of the BaseConv form]]", "[[Multi-query associative recall task]]"]
independent-of: [data, initialization, objective, algorithm, regime]
models: ["[[Associative recall task]]"]
about: ["[[Memory for selective recall]]"]
review: draft
---

Let the tokens of a [[Multi-query associative recall task|multi-query associative recall task]] be embedded as distinct vectors whose dimension is logarithmic in the size $c$ of the vocabulary. Then there is a BaseConv operator — one elementwise product of a linear projection with a convolution, the minimal gated convolution of [[arora2023zoology]] — that solves the task exactly, with a number of parameters and a run time that grow as the length of the sequence times the logarithm of the vocabulary, and in poly-logarithmically many layers.

```quote
Given an input $\bm{u}\in\{0,1\}^{N\times\mathcal{O}(\log{c})}$ to Mqar (where we assume that distinct tokens are embedded into distinct vectors in $\{0,1\}^{\mathcal{O}(\log{c})}$), there exists a BaseConv operator that solves Mqar for $\bm{u}$ using $\tilde{\mathcal{O}}(N\log{c})$ parameters as well as time complexity and $\tilde{\mathcal{O}}(1)$ layers.
```

## Proof

In the source, Section 4.2. Theorem 4.2 shows that BaseConv represents any arithmetic circuit up to a poly-logarithmic blow-up in the number of parameters and layers; the paper parallelizes a sequential insertion-and-membership algorithm for the task over dyadic intervals, so that it needs only poly-logarithmically many layers, converts it into an arithmetic circuit and applies Theorem 4.2.

## Remarks

- The number of layers is poly-logarithmic and not constant, which the source calls undesirable in practice; with filters that depend on the input the number of layers is constant (Theorem 4.5 of [[arora2023zoology]], on inputs with at most a bounded number of distinct interaction distances).
- The bound counts parameters, time and layers. It says nothing of a state size in bits, and BaseConv is a convolutional model whose memory of the past grows with the length of the sequence, so the comparison with a fixed state is not between like things.
- The construction is one the paper writes down; it says the weights "could in principle be learned" without proving that training finds them (Section 4.2).
- The bound is uniform in the sizes the theorem ranges over: it is stated for every input with tokens embedded into distinct binary vectors of $O(\log c)$ dimensions, at every length of the sequence, and the number of layers, written $\tilde O(1)$ in the quote, is the source's way of saying that the depth grows at most poly-logarithmically — which the paragraph after the theorem confirms when it calls the poly-logarithmic number of layers undesirable in practice.
- The `models` line of this note names no page. The hub `Model systems` plans one called [[Associative recall task]], but the task the source defines here is the multi-query one, which this note names in `assumes`; the planned page is described as recalling one key and not as this task, so naming it here would point the reader at a different model system. The setting this result is stated in is recorded through the task it assumes, and through the architecture condition of [[A gated convolution of the BaseConv form]].
- The source's own experiments go the other way on trained models: on synthetic data with a vocabulary of 8,192, gated convolutions of two layers do not exceed 0.9 accuracy unless the model dimension is at least the sequence length (Section 4.3, Claim 1), so the construction is not what training finds at the sizes it trains.