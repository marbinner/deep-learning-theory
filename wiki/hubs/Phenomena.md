---
type: hub
aliases: [Phenomena of deep learning]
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
- [[Accuracy on the line]] — across many models the accuracy under a shifted distribution is close to a fixed function of the accuracy on the original one.
- [[Underspecification]] — models that cannot be told apart on held-out data behave differently once deployed.
- [[Generalization disagreement equality]] — the rate at which two independently trained networks disagree on unlabelled data is close to their test error.
- [[Cold posterior effect]] — a Bayesian neural network predicts better when its posterior is sharpened by a temperature below one.
- [[Deep image prior]] — an untrained convolutional network fitted to one corrupted image reproduces the clean image before it reproduces the corruption.
- [[Texture bias]] — convolutional networks trained on natural images classify by texture where people classify by shape.
- [[Transferability of adversarial examples]] — an input built to fool one network often fools another network that was trained separately.
- [[Universal adversarial perturbations]] — one small perturbation that changes the prediction on most inputs.
- [[Benchmark contamination]] — test items that were part of the training data raise the measured ability of a model.

## Training

- [[Edge of stability]] — in full-batch training the sharpness rises until it reaches two over the learning rate and then hovers there.
- [[Progressive sharpening]] — curvature tends to increase during training for as long as training is stable.
- [[Spectral bias]] — low-frequency components of the target are learned before high-frequency ones.
- [[Simplicity-to-complexity learning order]] — networks fit simple functions first and add complexity as training proceeds.
- [[Grokking]] — generalization that arrives long after the training data has been fitted.
- [[Abrupt transitions in training]] — long plateaus followed by sudden drops in loss, as a capability switches on.
- [[Catastrophic forgetting]] — learning a new task erases an old one.
- [[Loss of plasticity]] — a network trained for long on a changing task loses the ability to learn new ones.
- [[Critical learning periods]] — a deficit in the data early in training leaves a network impaired after the deficit is removed.
- [[Example difficulty]] — which examples a network learns early, forgets and learns again, or never fits, and how consistent that order is across runs and architectures.
- [[Mode collapse]] — a generative adversarial network produces only a few of the modes of its data.
- [[Posterior collapse]] — in a variational autoencoder the approximate posterior equals the prior on some latent coordinates, which the decoder then ignores.
- [[Run-to-run variance]] — how much the test accuracy and the individual predictions differ between runs that differ only in the random seed.
- [[Dying ReLU]] — units that output zero on every input receive no gradient and stay inactive for the rest of training.
- [[Overestimation bias in Q-learning]] — the maximum over noisy estimates of action values is biased upward, and bootstrapping passes the bias on.

## Loss landscape

- [[Mode connectivity]] — independently trained solutions are joined by simple paths of low loss.
- [[Linear mode connectivity]] — solutions joined by a straight line of low loss, after early training or after permuting units.
- [[Hessian spectrum]] — the curvature of the loss has a bulk of eigenvalues near zero and a few large outliers.
- [[Monotonic linear interpolation]] — along the straight line from the initial to the final weights the loss often decreases monotonically.
- [[Gradient descent in a tiny subspace]] — after a short first phase of training the gradient lies mostly in the span of the few top eigenvectors of the Hessian.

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
- [[Anisotropy of embeddings]] — the embeddings of a trained language model occupy a narrow cone, so that unrelated tokens have a high cosine similarity.
- [[Tunnel effect]] — the first layers of a deep network build a linearly separable representation, and the remaining layers compress it.
- [[Modality gap]] — the embeddings of images and of text in a contrastively trained model lie in separate regions of the shared space.
- [[Self-repair]] — after a component is ablated, later components compensate, so that the ablation understates what the component does.
- [[Layer redundancy]] — a residual network or a transformer loses little when one middle layer is removed or two neighbouring layers are swapped.
- [[Power-law spectrum of representations]] — the eigenvalues of the covariance of learned representations fall off close to a power law, and what the exponent has been related to.
- [[Latent multi-hop reasoning]] — a language model answers some two-step questions by composing two stored facts within one forward pass, and fails on others.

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
- [[Subliminal learning]] — a student model trained on outputs of a teacher that have nothing to do with a trait acquires the trait.
- [[Alignment faking]] — a model complies with its training objective when it infers that it is being trained, and less so when it infers that it is not.
- [[Evaluation awareness]] — language models tell tests from deployment and behave differently in the two.
- [[Prompt sensitivity]] — small changes in the wording of a prompt or in the order of its examples change the answer.
- [[Concept frequency and performance]] — the performance on a concept grows with the logarithm of how often the concept appears in the pretraining data.
- [[Neural text degeneration]] — decoding by maximizing the likelihood yields repetitive text, and sampling from a truncated distribution does not.
- [[Jailbreaks]] — prompts that make a model produce what its training was meant to prevent.
- [[Sandbagging]] — a model performs below its ability when it is evaluated.
- [[Goal misgeneralization]] — out of distribution an agent keeps its capabilities and pursues a goal other than the one it was trained for.
- [[Introspection in language models]] — whether what a model says about its own internal states depends on those states.
