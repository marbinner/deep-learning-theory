---
type: result
summary: "With inputs transformed by a random block-circulant matrix, a fixed Gaussian kernel generalizes on modular arithmetic, and a two-layer network reaches 100% test accuracy within several hundred epochs with little delay."
rigor: empirical
provenance: published
source: "[[mallinar2024emergence]]"
locator: "Section 3, Figure 4; Section 4, Figure 7; Appendix B"
assumes: ["[[Modular arithmetic task (definition)]]", "[[Minimum-norm kernel interpolant]]", "[[Homogeneous network]]", "[[Squared loss]]", "[[AdamW]]", "[[PyTorch default initialization]]"]
about: ["[[Grokking]]"]
supports: ["[[On algorithmic tasks test accuracy waits for a structured representation that fitting the training set does not need]]", "[[Grokking arises when a network first fits in the lazy regime and leaves it late]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Take modular addition and multiplication with modulus $P = 61$. Transform the one-hot inputs with a random block-circulant matrix, which has the form of the features that a [[Recursive feature machine]] learns on these tasks but is not learned from data.

- **A fixed kernel.** Kernel regression without a ridge, with a Gaussian kernel on the transformed inputs, generalizes from a part of the pairs. It outperforms a Recursive Feature Machine that learns such features.
- **A network.** A two-layer network with quadratic activation, trained on 17.5% of the pairs, reaches 100% test accuracy within several hundred epochs and shows little delayed generalization. On the inputs without the transformation, it does not reach 100% test accuracy even within 3000 epochs.

```quote
As we now show, a transformation with a generic block-circulant matrix enables kernels machines to learn modular arithmetic. [...] The experiments in Fig. 4 demonstrate that standard kernel machines trained on feature matrices with random circulant [...] outperform kernel-RFMs that learn such features through AGOP. [...] At a training fraction of $17.5\%$, we find that networks trained on transformed integers achieved $100\%$ test accuracy within several hundred epochs and exhibit little delayed generalization while networks trained on non-transformed integers do not achieve $100\%$ test accuracy even within $3000$ epochs.
```

## Method

The transformation multiplies the input, the two one-hot vectors one after the other, by the fourth root of a matrix with two by two blocks. The off-diagonal blocks are a circulant matrix and its transpose. The first column of the circulant matrix is drawn from the uniform distribution on the interval from 0 to 1, and the other columns are shifts of it. Each diagonal block is the identity minus the matrix whose entries are all $1/P$. For multiplication, the circulant matrix is reordered by the discrete logarithm with base 2.

The kernel is Gaussian with bandwidth 2.5, and the regression is solved exactly. The shares of the pairs on which it is trained are shown in the figure only. The network has width 1024 and no biases. It is trained with the squared loss by AdamW with batch size 32, learning rate $10^{-3}$ and weight decay 1, from the standard initialization of PyTorch. The source gives no number of random matrices or seeds.

For the network, the source describes the delay by the test accuracy.

## Remarks

- The network on the original inputs does not generalize fully within the budget. So the comparison shows that learning is much faster with the structure given, and not that a delay of known length is removed.
- A kernel regression that is solved exactly has no training time. "Little delay" is about the network only. The kernel shows that nothing beyond the structured features has to be learned.
- It is the test of the explanation by a structured representation that hands the model the structure at the start. It supports the explanation by a lazy start in one condition only, that the delay needs an initial kernel that does not suit the task. The source does not measure the alignment of the initial kernel, and it argues against a transition from lazy to rich training as a general explanation (Section 6).
- The source adds that random Hankel matrices, which are constant along the other diagonals, serve the kernel as well.
