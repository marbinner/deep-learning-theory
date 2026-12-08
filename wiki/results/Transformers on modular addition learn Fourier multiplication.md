---
type: result
summary: A one-layer transformer that groks addition modulo a prime computes it with a sparse Fourier algorithm, mapping residues to sines and cosines at a few key frequencies and combining them with trigonometric identities.
rigor: empirical
provenance: published
source: "[[nanda2023progress]]"
locator: "Sections 3.1 and 4"
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
review: draft
---

In a one-layer transformer trained with weight decay on addition modulo a prime $P$, with $30\%$ of all input pairs used for training, the network that generalizes implements the following algorithm, which its authors call **Fourier multiplication**.

- The embedding maps each input residue to the sine and cosine of $\omega_k u$ and $\omega_k v$, for a small set of key frequencies $\omega_k = 2\pi k / P$.
- The attention and multilayer-perceptron layers combine these values with the addition identities, so that the network represents $\cos(\omega_k(u+v))$ and $\sin(\omega_k(u+v))$.
- The output and unembedding matrices assign to the logit of a candidate result $z$ a contribution proportional to $\cos(\omega_k(u+v-z))$, summed over the key frequencies.

The sum of cosines is largest at $z = u + v \bmod P$, where every term equals one, and is much smaller at the other residues, where the terms largely cancel. The network therefore predicts the sum by constructive interference in the Fourier basis.

> [!notation]
> - $P$ — the prime modulus of the addition task.
> - $u$, $v$ — the two input residues modulo $P$.
> - $z$ — a candidate result, a residue modulo $P$.
> - $\omega_k$ — the $k$-th key frequency, $\omega_k = 2\pi k/P$.

## Method

The mainline model is a one-layer ReLU transformer with token embeddings of dimension 128, four attention heads of dimension 32, a multilayer perceptron of width 512, and no LayerNorm or tied embedding and unembedding matrices. It is trained on addition modulo 113 with $30\%$ of the $113 \cdot 113$ input pairs, by full-batch AdamW with learning rate $0.001$ and weight decay $1$, for 40,000 epochs.

The algorithm is supported by four kinds of evidence: the weights and activations are periodic in the inputs; the neuron–logit map is approximated by a sum of sinusoids at a few frequencies; the attention heads and a multilayer-perceptron neuron are approximated by degree-two polynomials in trigonometric functions of one frequency; and ablating the key frequencies removes the network's ability to add, while ablating the other frequencies does not. Appendix C.2 reports that every generalizing model trained with weight decay implements some variation of the algorithm, across depths, prime moduli and data fractions.

## Remarks

This is a mechanistic description of one task, not a derivation that gradient descent must find the Fourier algorithm. The paper also defines progress measures from the same decomposition: the restricted loss keeps only the key frequencies, and the excluded loss removes them. They are used in [[Grokking passes through memorization, circuit formation and cleanup]].
