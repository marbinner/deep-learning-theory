---
type: phenomenon
summary: "Networks prefer simple functions, both at initialization and under training."
home:
  - "[[Generalization]]"
  - "[[Phenomena]]"
prerequisites: []
frameworks: []
models: []
status: partial
review: draft
---

> [!claim]
> Networks learn simple patterns before fitting random labels, and deeper networks map their inputs to embeddings of lower effective rank, at initialization and after training.

**Simplicity bias** is the family of observations that deep networks prefer simple hypotheses: on a training set that mixes real and random labels a network fits the real patterns first ([[arpit2017closer]]), and a deeper network, linear or not, maps its inputs to embeddings of lower [[effective rank of a matrix (definition)|effective rank]], both at initialization and after training ([[huh2023low]]). The name comes from the second paper, whose title is *The Low-Rank Simplicity Bias in Deep Networks* and which gathers a body of related findings under the heading "simplicity bias" in its related work; the first paper states the learning-order result without using the name. The observations matter because they say what a network reaches *before* it can fit anything hard: a preference that is part of the inductive bias of the model and the training procedure together, and that the second paper reads as one reason heavily over-parameterized networks generalize, since its bias "may also explain why they generalize despite being over-parameterized". This page collects the observations, the models in which they are proved, and the explanations that have been offered.

## The phenomenon

The phenomenon was reported as an ordering in time. [[arpit2017closer]] train a network on a set in which a fraction of the labels has been replaced by random ones and record both the training and the validation accuracy throughout training.

![[Networks learn simple patterns before fitting random labels]]

With 20% to 80% of the labels replaced, the network reaches its maximum accuracy on the clean validation set *before* its training accuracy becomes high, and the validation accuracy then falls as it fits the noise. The paper reads this as the model learning "the simple and general patterns of the real data before fitting the noise", and measures the complexity of the learned function by the *critical sample ratio*, the fraction of validation points for which some point within a small box around it is predicted a different class. The ratio is higher for noisier training sets, and it rises as the network moves from fitting the real labels to fitting the noise, which the authors read as a more complex decision boundary for the noise.

The same paper contrasts real and random data directly.

![[Training on random labels differs qualitatively from training on real labels]]

On real data some examples are consistently easy or hard after one epoch, while on random data the differences between examples are much smaller; the loss sensitivity to an example is concentrated on a few examples on real data but high for almost every example on random data. The authors read these differences as evidence that a network does not fit real data by the brute-force process that fits random labels.

The bias also has a structural form, in which depth is the varied quantity. [[huh2023low]] vary the depth of a network and measure the [[effective rank of a matrix (definition)|effective rank]] of the [[feature Gram matrix (definition)|feature Gram matrix]] of the features it computes, at random initialization and after training.

![[Deep networks are biased towards low-rank embeddings of the data]]

On least-squares tasks with linear networks and on classification with non-linear ones, the deeper network maps its inputs to embeddings of lower effective rank: the distribution of $\rho$ shifts to lower values with depth at initialization (Observation 3.1), the converged solution of a deeper network has lower effective rank even when both it and a shallower one reach zero training error (Observation 3.2), the bias persists under momentum, ADAM, L-BFGS, CMA-ES and random search (Observation 3.3), and re-initializing a shallow network with the layer distribution of a deep one does not remove it (Observation 3.4). The source is explicit that this is a statement about the embeddings and not about the function: "we do not make any claims on the simplicity of the function, but only on the simplicity – lower effective rank – of the embeddings".

## The smallest model that shows it

No model proves the learning-order result, which is empirical. The smallest model in which an ordering of the same kind is proved is a [[deep linear network (definition)|deep linear network]] trained on [[whitened inputs]], where the order in which the modes of the data are learned is exact.

![[Singular modes of a deep linear network are learned in order of decreasing singular value]]

For a [[training-aligned initialization]], the strength of each singular mode of the data follows a sigmoid whose half-rise time falls roughly as the inverse of the mode's singular value, so the modes are learned from the largest singular value downwards. The result is for a student that already has the singular vectors of the data; a randomly initialized student follows the same order with a lag, longer for deeper students ([[lampinen2019analytic]]). It is a statement about a linear map fitted to a fixed target, not about a network trained to classify, and it says nothing about the effective rank of an embedding.

The structural form of the bias has one theorem among the sources of this page, for the effective rank at initialization.

![[The effective rank of a product of random Gaussian matrices decreases with the number of factors]]

For a [[deep linear network (definition)|deep linear network]] whose layers are i.i.d. Gaussian, in the limit of infinite width, the [[effective rank of a matrix (definition)|effective rank]] of the product of its weight matrices decreases monotonically with the number of factors. This is a statement about initialization, not about training, and the source's own theory "depends on many assumptions, such as infinite width networks and the distribution of the weights". The source presents the theorem as a natural connection to random matrix theory, and does not connect it to the conjecture; the wiki's reading is that it is at least consistent with the conjecture in the linear case.

## Explanations

The accounts below are the article's own grouping. [[huh2023low]] compare only their own work with the existing theoretical works on gradient-descent biases, saying these "are not mutually exclusive and are a likely complement"; none of the papers compares its account with the others'.

The first is the parameter-volume account of [[huh2023low]].

![[Deeper networks map more parameter volume to low-rank embeddings]]

Deeper networks devote a greater proportion of parameter space to low-rank embeddings, so the source expects that "a typical search algorithm would likely encounter parameters that map to low effective rank embeddings regardless of initialization". The measurements at initialization support it, and the optimizer ablation is consistent with it, but the source itself notes that the volume of the parameter space is not what gradient descent explores, and the conjecture remains open.

The second is an account of what the algorithm does. In a deep linear network the modes of the data are learned strongest first, so the network fits the structure with the largest singular values before the rest; the source reads the slower learning of randomized data as the mode-detection wave reaching the diluted signal later ([[lampinen2019analytic]]). This is an ordering of the same kind as the learning-order result, proved in the linear case.

The third is an account of what the network learns when the labels carry no signal. [[maennel2020what]] prove that, in their setting, the covariance of the first-layer weights after training on random labels is aligned with the covariance of the inputs.

![[First-layer weights trained on random labels align with the input covariance]]

The alignment is measured in trained convolutional networks on CIFAR-10, with real as well as random labels.

![[First-layer filters stay aligned with the input covariance during training]]

Even when the labels are random, then, the first layer learns the principal directions of the input distribution: a structure imposed by the data rather than by the labels. The source does not say the alignment explains the learning order; it reads it as what is learned, and as the reason pre-training on random labels can transfer.

## How robust is it?

The learning-order result is reported on two datasets and two families of architecture — two-layer multilayer perceptrons on MNIST and small AlexNet-style convolutional networks on CIFAR-10 — for label-replaced datasets with 20% to 80% of the labels replaced ([[arpit2017closer]]). It is an empirical finding and no theorem supports it. The low-rank bias is reported across optimizers and initializations: it appears under momentum, ADAM, L-BFGS and CMA-ES — all of which reach zero training loss — and under random search, which does not; it survives re-initialization with the layer distribution of a deeper network; and it appears in linear networks and in ReLU, Tanh, GeLU and sinusoidal networks ([[huh2023low]]).

It is not robust to depth alone. On least-squares tasks whose target is high rank, deeper ReLU networks reach a higher training loss than shallow ones, so the same bias that helps on low-rank targets hurts on high-rank ones; the source reports that beyond a depth the gain from linear over-parameterization disappears and can reverse ([[huh2023low]]). The theorems that support the bias are asymptotic in the width or specific to Gaussian layers, and the learning-order result has no theorem at all.

## What is not understood

The central explanation is a conjecture. [[Deeper networks map more parameter volume to low-rank embeddings]] says that deeper networks map more parameter volume to low-rank embeddings, and the source supports it with measurements at initialization, but no theorem connects the volume of the parameter space to what training finds. The step from matrix factorization to a trained network is not made: the theorems of [[arora2019implicit]] and [[razin2020implicit]] are about a product of matrices fitted to complete a matrix, and whether the low-rank bias of a trained network is the same phenomenon is the question the article asks.

The relation between the two forms of the bias is not established. The learning-order result of [[arpit2017closer]] and the low-rank bias of [[huh2023low]] are measured on different quantities — a decision-boundary complexity and an effective rank — and no source states that they are the same phenomenon or that one causes the other. What "simple" means differs between them, and the source of the low-rank bias is explicit that it claims nothing about the simplicity of the function.

Whether the preference for simple functions is a property of the optimizer, of the parameterization, or of the data is left open. [[huh2023low]] separate the optimizer from the parameterization — the bias persists across a range of optimizers (Observation 3.3) and depth controls the solution whatever the initialization (Observation 3.4) — but among the sources of this page none separates the parameterization from the data; [[arpit2017closer]] show by experiments that "the degree of memorization and generalization in DNNs depends not only on the architecture and training procedure ..., but also on the training data itself", not with a theorem.

## See also

- [[Low-rank bias]], for the structural form of the bias that depth induces.
- [[Spectral bias]], for the order in which the frequencies of a target are fitted.
- [[Memorization of random labels]], for the fitting of random labels that the learning-order result is about.
- [[Implicit bias of gradient descent]], for the selection among interpolating solutions that the low-rank bias is a case of.
- [[Simplicity-to-complexity learning order]], for the order of fitting that the learning-order result states.