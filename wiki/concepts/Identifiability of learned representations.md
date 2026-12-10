---
type: concept
summary: When the data determine a learned representation up to a simple transformation, and why a nonlinear latent-variable model with an unconditional prior is not identifiable.
home: "[[Feature learning]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> A learned representation is identifiable when the distribution of the data determines it up to a transformation that the model fixes; without extra structure a nonlinear latent-variable model with an unconditional prior is not identifiable; with an observed auxiliary variable its sufficient statistics are determined up to an invertible linear map and a constant, and, with no noise, the latents themselves only up to that map and pointwise nonlinearities (with noise, the posteriors of the latents up to an analogous indeterminacy); in a discriminative model its representation is determined up to an invertible linear map.

Two networks trained on the same data from different initializations need not compute the same function, and there is no reason in general why their hidden layers should agree. **Identifiability** is the property that would rule this out: it says that the distribution of the data admits only one model, or one representation, up to transformations that the model itself declares harmless. The classical form of the question comes from independent component analysis, where the components are recovered up to a permutation and a scaling ([[hyvarinen2023identifiability]]), and the modern form asks the same of the representation that a deep network learns. The answer is a trade-off: the more freedom the model has, the less of its representation the data determine, and the theorems below say exactly how much freedom an equivalence class may absorb.

## Intuition

A model is identifiable when two parameter values that assign the same distribution to the observations are the same parameter value, and [[Identifiability of a model]] states this. A deep network does not meet the definition: permuting the units of a hidden layer, or rescaling one and inversely rescaling the next, gives another parameter vector with the same function. The useful question is therefore what remains determined, and the results answer it by naming an equivalence relation and proving that any two models that fit the data equally well fall in the same class. [[Identifiability up to an equivalence relation]] states that weaker form.

The failure is not a defect of an algorithm but a property of the model class. In a latent-variable model the observations are a nonlinear image of latents, and the freedom in the image is what erases them: for any transformation of the latents one can change the mixing function so that the distribution of the observations stays the same. [[Nonlinear latent-variable models with an unconditional prior are not identifiable]] makes this precise, and it applies to a latent-variable model whose prior on the latents is unconditional, such as the usual autoencoder.

What restores the answer is structure that the data carry beyond the marginal distribution of the observations. One kind is an observed variable that changes the distributions of the latent components, such as a time index, a segment label or a class label. Another is the form of a discriminative likelihood: if a model is trained to assign the right distribution to a target, its representation is pinned by that task. Both kinds end at the same place, an invertible linear map: of the sufficient statistics up to a constant in the generative case, and of the representation in the discriminative one.

## The smallest model that shows it

The smallest case is the one in which the indeterminacy is visible without a network. Take a latent variable $z$ with a standard normal distribution and let the observation be $x = g(z)$ with $g$ linear and orthogonal. Then $g(z)$ is standard normal for every orthogonal $g$, so the distribution of the observations is the same for all of them, while the latents that generated a given $x$ are different. The data determine the distribution of the observations and nothing about the orientation of the latents. This is the factor rotation of classical factor analysis ([[hyvarinen2023identifiability]], Section 2), and it is the case that [[Nonlinear latent-variable models with an unconditional prior are not identifiable]] generalizes: an arbitrary smooth transformation of the latents does the same job.

The smallest case on the other side is a two-class discriminative model. Let the representation be one-dimensional, $h(x) = w^\top x$, and let the two classes have context values $+1$ and $-1$. The probability of a class is a function of $w^\top x$ alone, so a second model with $w' = 2w$ assigns exactly the same probabilities if its context values are halved. The representation is determined only up to a nonzero scale factor, which is the one-dimensional case of the invertible linear map of [[Learned representations of a canonical discriminative model are linearly identifiable]]. With $M$ representation dimensions the scale becomes an arbitrary invertible $M \times M$ matrix, and no coordinate of the representation is determined on its own.

## Formal statement

The negative result is the base of the subject. It says that independence of the components, which independent component analysis assumes together with non-Gaussianity, is not enough once the mixing function is nonlinear.

![[Nonlinear latent-variable models with an unconditional prior are not identifiable]]

The constructive result replaces the missing information by an observed auxiliary variable. The latent components are independent given that variable, and the variable must change their distributions enough; under those conditions the sufficient statistics of the latents are recovered up to an invertible linear map and a constant.

![[Identifiability of a conditionally factorial latent-variable model up to a linear transformation]]

The third result is about a discriminative model rather than a generative one. The likelihood has the form of a softmax over the inner product of a representation of the input and a context map of the target, which covers supervised classification and several self-supervised objectives, and the representation is recovered up to an invertible linear map under a diversity condition on the targets.

![[Learned representations of a canonical discriminative model are linearly identifiable]]

## Evidence and limits

All three results are theorems about models in the population. The two positive results compare two models that assign exactly the same distribution, and the negative one is a construction; together they say what the limit of infinite data would determine, and not how close a finite run comes. The experiments in [[roeder2021linear]] measure the linear similarity of the representations of trained models and find that it rises with the dataset size and the capacity of the network; that is evidence about the approach to the limit, and the source reads it as support for the theorem. The experiments in [[khemakhem2020variational]] recover the sources of synthetic non-stationary time series with a known generating model, and use the recovered sources for causal discovery on fMRI data; the paper reports the recovered sources and the estimated graphs.

The equivalence classes are wide. [[Learned representations of a canonical discriminative model are linearly identifiable]] allows any invertible linear map, so two identifiable models can disagree by a rotation, a reflection or a shear, and a coordinate of one representation has no meaning in the other without estimating the map. [[Identifiability of a conditionally factorial latent-variable model up to a linear transformation]] recovers the vector of sufficient statistics up to such a map and a constant; the source's later theorems reduce the map to a permutation under further conditions, and this page does not state them. Neither result pins down the parameters of a deep network: [[roeder2021linear]] says that parameter-space identifiability is not reasonably satisfiable for a deep network, and [[khemakhem2020variational]] recovers the sufficient statistics only up to the map and a constant.

What the results do not cover is the setting in which most representations are learned: a network trained by stochastic gradient descent on a finite sample, which need not reach the optimum of the population likelihood, and, for the generative result, without an observed auxiliary variable. The theorems say what the optimum would determine, and the gap between that and a trained network is the part of the subject that is not settled.

## Relation to other ideas

Identifiability is one answer to the question of the [[Feature learning]] hub, what structure training puts into a representation. It bears on the same question as [[Representational similarity]], which measures whether different networks learn the same representations, and the [[Platonic representation hypothesis]], the proposal that models trained on different data converge to a shared representation.

The linear equivalence class connects the results to the [[Linear representation hypothesis]], which proposes that concepts are directions in an activation space: when a representation is determined only up to a linear map, a direction means something within one model, and relating it to a direction of another model requires that map. The [[Sparse autoencoders recover more interpretable features than the neuron basis|sparse autoencoder]] finding compares its dictionaries with independent component analysis, which is the linear case of the problem on this page.

Identifiability is not the same question as usefulness: [[Representation learning for transfer]] asks when features learned on one task reduce the samples needed on another, which is a statement about a downstream task rather than about what the data determine.
