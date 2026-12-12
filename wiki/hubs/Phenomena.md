---
type: hub
summary: Empirical regularities of trained networks that any theory of deep learning has to explain.
symbol: '\exists'
lists: phenomenon
---

A phenomenon is something observed repeatedly in experiments, stated without reference to its explanation. Each page says how robust the observation is, in which settings it has been reproduced, and which explanations compete. Phenomena are listed here by the question they bear on.

## Generalization

- [[Double descent]] — test error peaks where the model just fits the training data, then falls again as the model grows.
- [[Memorization of random labels]] — standard networks reach zero training error on randomly labelled data.
- [[Benign overfitting]] — interpolating noisy labels can cost almost nothing in test error when the data has many unimportant directions.
- [[Simplicity bias]] — networks prefer simple functions, both at initialization and under training.
- [[Adversarial examples]] — imperceptible changes to an input that flip the prediction, and the competing explanations for them.
- [[Shortcut learning]] — networks rely on easy, spurious features that fail when the distribution shifts.
- [[Memorization of training data]] — language models that reproduce training text verbatim.

## Training

- [[Edge of stability]] — in full-batch training the sharpness rises until it reaches two over the learning rate and then hovers there.
- [[Progressive sharpening]] — curvature tends to increase during training for as long as training is stable.
- [[Spectral bias]] — low-frequency components of the target are learned before high-frequency ones.
- [[Simplicity-to-complexity learning order]] — networks fit simple functions first and add complexity as training proceeds.
- [[Grokking]] — generalization that arrives long after the training data has been fitted.
- [[Abrupt transitions in training]] — long plateaus followed by sudden drops in loss, as a capability switches on.
- [[Catastrophic forgetting]] — learning a new task erases an old one.
- [[Loss of plasticity]] — a network trained for long on a changing task loses the ability to learn new ones.

## Loss landscape

- [[Mode connectivity]] — independently trained solutions are joined by simple paths of low loss.
- [[Linear mode connectivity]] — solutions joined by a straight line of low loss, after early training or after permuting units.
- [[Hessian spectrum]] — the curvature of the loss has a bulk of eigenvalues near zero and a few large outliers.

## Representations

- [[Neural collapse]] — late in training, the last-layer features of each class collapse onto the vertices of a symmetric simplex.
- [[Lottery ticket hypothesis]] — dense networks contain sparse subnetworks that train to full accuracy from their original initialization.
- [[Superposition]] — networks represent more features than they have dimensions by using almost-orthogonal directions.
- [[Representational similarity]] — measuring whether different networks learn the same representations, and the evidence that they converge.
- [[Low-rank bias]] — trained weight matrices and representations tend to have low effective rank.
- [[Dimensional collapse]] — representations that occupy only a low-dimensional subspace of the space available.
- [[Heavy-tailed self-regularization]] — the spectra of trained weight matrices develop power-law tails whose exponent tracks the quality of the model.
- [[Attention sinks]] — initial tokens that receive a large share of attention regardless of their content.
- [[Massive activations]] — a few activations that are orders of magnitude larger than the rest and act as biases.

## Scale

- [[Neural scaling laws]] — test loss falls as a power law in data, parameters and compute over many orders of magnitude.
- [[In-context learning]] — a trained sequence model learns a new task from examples in its input, with no weight updates.
- [[Emergent capabilities]] — abilities that appear abruptly as scale grows, and the argument that some of this is an artefact of the metric.
- [[Induction heads]] — an attention circuit that completes repeated patterns, whose formation coincides with a jump in in-context ability.
- [[Model collapse]] — models trained on the outputs of earlier models lose the tails of the original distribution.
- [[Reversal curse]] — models trained on 'A is B' that fail to answer 'B is A'.
- [[Lost in the middle]] — models that use information at the start and end of a long context better than in the middle.
- [[Reward hacking]] — policies that exploit flaws of the reward instead of doing the task.
- [[Emergent misalignment]] — narrow fine-tuning on insecure code that produces broadly misaligned behaviour.
- [[Sycophancy]] — models that tell users what they appear to want to hear.
