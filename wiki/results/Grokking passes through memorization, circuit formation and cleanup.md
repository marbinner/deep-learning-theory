---
type: result
summary: In modular addition, grokking splits into memorization, circuit formation and cleanup; the generalizing circuit is formed before test accuracy rises, and the rise coincides with weight decay removing the memorizing component.
rigor: empirical
provenance: published
source: "[[nanda2023progress]]"
locator: "Section 5.2 and Figure 7"
uses: ["[[Transformers on modular addition learn Fourier multiplication]]"]
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
review: draft
---

For the one-layer transformer on addition modulo 113 trained on $30\%$ of the input pairs, training divides into three phases, read from two progress measures and from the norm and Fourier sparsity of the weights.

- **Memorization (epochs 0 to about 1.4 thousand).** The training loss falls and the excluded loss falls with it, while the test loss, the restricted loss and the sparsity of the weights in the Fourier basis stay roughly flat. The network fits the training pairs without using the key frequencies of the final algorithm.
- **Circuit formation (about 1.4 thousand to 9.4 thousand).** The excluded loss rises, the restricted loss begins to fall, and the squared weight norm falls. On the training set the network moves from memorization to the Fourier algorithm, although the test loss does not yet improve.
- **Cleanup (about 9.4 thousand to 14 thousand).** The excluded loss plateaus, the restricted loss continues to fall, and the squared weight norm drops sharply. The test loss falls abruptly in this phase, as weight decay removes the memorizing component in favour of the lower-norm generalizing circuit.

The mainline run groks during cleanup, after the circuit that solves the task has already been built. This is the sense in which the paper reports that grokking is not a sudden shift: the weights make continuous progress toward a generalizing mechanism, and only the removal of the memorizing part is visible as a jump in test accuracy.

## Method

The training run is the mainline model of [[nanda2023progress]]: a one-layer ReLU transformer without LayerNorm, dimension 128, four attention heads of dimension 32, a multilayer perceptron of width 512, trained by full-batch AdamW with learning rate $0.001$ and weight decay $1$ for 40,000 epochs on $30\%$ of the pairs modulo 113.

The restricted loss is the loss after a two-dimensional discrete Fourier transform of the logits in the two inputs, keeping only the constant term and the 20 terms at the five key frequencies and zeroing the rest. The excluded loss is the training loss after removing those key frequencies instead. The paper also plots the Gini coefficient of the Fourier components of the embedding and neuron–logit matrices and the sum of squared weights. The phase boundaries are read from these curves for the mainline run and checked against other seeds and architectures in Appendix C.2.

## Remarks

The phase boundaries are descriptive: the paper does not derive them from a dynamical theory, and the progress measures are specific to tasks whose generalizing algorithm has a sparse Fourier description. Similar curves are reported for other seeds, other primes and a two-layer transformer, with different timing. The alternative optimization-level account in [[Grokking is a two-timescale phenomenon driven by weight decay]] describes a two-phase behaviour rather than these three empirical phases; the two descriptions are not in conflict, since they measure different things.
