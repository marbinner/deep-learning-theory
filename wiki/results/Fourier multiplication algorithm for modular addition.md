---
type: result
summary: A one-layer transformer that has generalized on modular addition represents numbers by sines and cosines at a few frequencies and adds them with trigonometric identities.
rigor: empirical
provenance: published
source: "[[nanda2023progress]]"
locator: "Sections 3.1 and 4"
about: ["[[Grokking]]"]
review: draft
---

Consider a one-layer ReLU transformer trained on a [[Modular addition task]] with $P = 113$, 30% of the input pairs, full-batch AdamW with learning rate $10^{-3}$, weight decay $1$ and a budget of 40,000 epochs, after it has reached near-perfect test accuracy. It then implements the following algorithm, which the paper calls **Fourier multiplication**.

- The embedding maps the residues $a$ and $s$ to $\sin(\omega_k a)$, $\cos(\omega_k a)$, $\sin(\omega_k s)$ and $\cos(\omega_k s)$ at a small set $J$ of key frequencies.
- The attention and MLP layers compute $\cos(\omega_k(a+s))$ and $\sin(\omega_k(a+s))$ from these with the trigonometric addition formulas.
- For each output symbol $c$, the unembedding computes a logit proportional to $\cos(\omega_k(a+s-c))$ and sums these over $k \in J$. Each term is largest at $c = a+s \bmod P$, and the sum makes the logit at that symbol much larger than at any other.

```quote
We claim that the learned networks use the following algorithm (Figure 1): Given two one-hot encoded tokens $a,b$ map these to $\sin({w_{k}a})$, $\cos(w_{k}a)$, $\sin(w_{k}b)$, and $\cos({w_{k}b})$ using the embedding matrix, for various frequencies $w_{k}=\frac{2k\pi}{P},k\in\mathbb{N}$. [...] We refer to this algorithm as Fourier multiplication, and will justify our claim in detail in Section 4. [...] In this section, we describe four lines of evidence that our transformers are using the Fourier multiplication algorithm described in Section 3.1.
```

```figure
id: fourier-multiplication-logit
title: Unweighted sum of cosine terms against output symbol *c* for the five key frequencies
about: The unweighted schematic sum of cos(ω_k(a+s−c)) over the five key frequencies *k* ∈ {14, 35, 41, 42, 52} with ω_k = 2πk/113, from the unembedding step of the Fourier multiplication algorithm in Section 3.1, Eq. (1), and the key frequencies in Section 4.1 of Nanda, Chan, Lieberum, Smith and Steinhardt (2023), "Progress measures for grokking via mechanistic interpretability"; it is not the fitted weighted logit approximation of Section 4.2, where the coefficients α_k are fitted separately by least squares. Drawn for output symbol *c* from 0 to 112 with *P* = 113 and the target residue *a* + *s* mod *P* set by the control.
x: output symbol *c* | 0 .. 112
y: unweighted sum of cosine terms | -4 .. 5.2
control: target | target residue *a* + *s* mod *P* | 0 .. 112 step 1 | 56
let: w = 2 * pi * (x - target) / 113
series: sum of cosines | cos(14 * w) + cos(35 * w) + cos(41 * w) + cos(42 * w) + cos(52 * w)
rule: x = target | the target residue *a* + *s* mod *P*
```

> [!notation]
> - $J$ — the set of key frequencies of a trained model.
> - $\omega_k$ — the angular frequency of index $k$, $\omega_k = 2\pi k/P$.

## Method

The mainline model has one layer, embedding width 128, four attention heads of dimension 32, 512 MLP units and learned positional embeddings, and no LayerNorm. It is trained on 30% of the $113^2$ pairs for 40,000 epochs with full-batch AdamW, learning rate $10^{-3}$ and weight decay $1$.

The algorithm is established by four kinds of evidence, all on this trained model.

- **Periodicity.** The embedding matrix, the attention patterns, the MLP activations and the logits are periodic in the input symbols. The embedding is sparse in the Fourier basis, with five frequencies used in later parts of the model.
- **Composition of weights.** The neuron-to-logit map is well approximated by the ten directions given by the sine and cosine of the five key frequencies; the residual has Frobenius norm below 0.55% of the norm of the map. Projecting the MLP activations on those directions gives approximate multiples of $\cos(\omega_k(a+s))$ and $\sin(\omega_k(a+s))$, with more than 90% of the variance explained.
- **Approximation of the logits.** A sum of five terms $\cos(\omega_k(a+s-c))$ fitted by least squares explains 95% of the variance of the logits.
- **Ablations.** Setting the key frequencies in the logits to zero reduces performance to chance, while setting the other 95% of frequencies to zero slightly improves it.

## Remarks

The paper repeats the analysis for four other random seeds, for two-layer transformers and for other primes, and finds a version of the same algorithm in every model that generalizes with weight decay. The key frequencies differ between runs; the other seeds have three or four key frequencies rather than the five of the mainline model. The result says what algorithm the trained network implements, not why that algorithm is the one training selects.
