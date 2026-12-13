---
type: assumption
summary: "The layer runs in exact real arithmetic without LayerNorm, with softmax attention and a two-layer ReLU MLP, the base formulation of the source's expressivity results."
axis: architecture
source: "[[xie2026expressivity]]"
locator: "Section 2.1, Eq. (1); Limitations"
review: draft
---

The transformer layer of the source's expressivity results runs in exact real arithmetic without LayerNorm: a bidirectional softmax-attention layer with a two-layer position-wise ReLU MLP, as in Eq. (1) of the source, with no rounding of its numbers. The source says it follows prior analyses (Chiang and Cholak, 2022; Kozachinskiy et al., 2026) in taking this base formulation, to isolate the expressivity of softmax attention and ReLU MLPs; Section 3 and Proposition 3 of the source operate under it, and its Limitations section says the constructions with decaying margins need $\Omega(\log s)$-bit precision in hardware, where $s$ is the input length.

```quote
Following prior analyses (Chiang and Cholak, 2022; Kozachinskiy et al., 2026), our base formulation uses exact real arithmetic without LayerNorm to isolate the expressivity of softmax attention and $\operatorname{{\color[rgb]{0,0.4766,0.3672}ReLU}}$ MLPs. [...] § 3 and Proposition 3 operate in exact real arithmetic without LayerNorm.
```

> [!notation]
> - $s$ — the length of the input sequence, as in [[A nine-layer looped transformer runs SUBLEQ programs]], since the wiki reserves $n$ for the number of training examples; the source writes it `n`.

## Remarks

- The condition is on the arithmetic of the layer, not on the parameters: it rules out any rounding of the forward pass, which is what the finite-precision conditions of this wiki bound. It is the opposite of [[Finite-precision state with order-independent softmax sums]], which the source's communication lower bounds assume; the two are not comparable, one says the numbers are exact and the other that they carry a fixed number of bits.
- The layer is bidirectional softmax attention without LayerNorm, as the source's Limitations section records; causal masking is not covered, and the source leaves it open.
- The lower bounds of the pointer-chasing and disjointness theorems of [[xie2026expressivity]] (Theorems 4 and 6) do not hold under this condition: they hold under [[Finite-precision state with order-independent softmax sums]], and the source says exact arithmetic lets one infinite-precision scalar encode arbitrarily many bits (Section 4.2).