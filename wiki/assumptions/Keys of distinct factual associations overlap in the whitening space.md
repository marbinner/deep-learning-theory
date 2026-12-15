---
type: assumption
summary: The keys of a layer's factual associations are not mutually orthogonal in the whitening space of their covariance, so edits to one association interfere with the others.
axis: regime
source: "[[hu2025knowledge]]"
locator: "How to Understand p(·,·); Universal in Language Models"
review: draft
---

The keys that the [[Transformer feed-forward layer as a key-value memory|feed-forward layers]] of a pretrained language model pair with its [[factual association]]s are not mutually orthogonal in the whitening space of their uncentered covariance: for some pairs of distinct associations the normalized whitening-space inner product of [[Overlapping keys make sequential edits interfere in proportion to their normalized inner product|the interference coefficient]] is non-zero. The condition is about the geometry of the keys as training leaves them, a measured fact of trained models rather than a counting condition: [[Associations exceed the key-space dimension]] states a related limitation of the key space, but the source states the overlap without conditioning it on any count of stored associations. The source measures the condition in every layer of GPT-2 Small, Medium and Large, GPT-J, Pythia-1B, Pythia-2.8B, Pythia-6.9B, Llama-2-7B, Llama-2-13B, Llama-3-8B and Llama-3.1-8B: the matrix of pairwise coefficients of the 128 sampled CounterFact items has non-zero off-diagonal entries in all of them, with a zero-mean, heavy-tailed distribution whose kurtosis rises with model size.

```quote
Returning to the problem, if we aim to achieve perfectly lossless knowledge editing, this is equivalent to requiring both $\Delta_{o}$ and $\Delta_{e}$ to be zero matrices. This in turn means we expect $p(\cdot,\cdot)$ to be zero, which is equivalent to expecting that knowledge activations are orthogonal in the whitening space. Consequently, this implies that we expect the language model to store different pieces of knowledge in orthogonal directions in the whitening space, and thus that knowledge superposition does not exist in the whitening space. Conversely, if such superposition exists, then the representations are not orthogonal and we cannot achieve perfectly lossless knowledge editing.
```

## Remarks

- The condition rules out lossless editing of every association by the closed-form update: [[Overlapping keys make sequential edits interfere in proportion to their normalized inner product]] shows that the interference of the edits is a sum of the coefficients times the edit residuals, so a single non-zero coefficient already breaks losslessness, however small.
- The source's measurement is of $128 \times 128$ pairs of keys per layer, and its kurtosis scaling law says the overlap weakens as models grow; in every layer of every model it studied the off-diagonal coefficients are non-zero (line 279).
- [[Associations exceed the key-space dimension]] is a counting condition on the key space that this wiki records alongside; the source does not state the overlap as following from any count, so this page links the two as related limitations, not as one condition implying the other.