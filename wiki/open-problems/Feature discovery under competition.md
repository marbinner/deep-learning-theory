---
type: open-problem
summary: "When two or more features each predict the label, under which setups does learning one feature prevent training from relying on another, and how does this depend on predictivity, ease of learning, model and objective?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> When two or more features each predict the label, under which data, architecture, objective and training run does learning one feature prevent the model from relying on another, and how does this depend on predictivity and ease of learning?

## The question

The Open problems hub asks when two features each predict the label, can learning the stronger one prevent SGD from ever finding the other? This page reads the results below as separate settings for that question rather than as a single published conjecture; in this page's grouping they differ in what counts as a feature (input coordinates in Shah et al., singular directions of a linearized network in Pezeshki et al., a representation in Xue et al.), in what counts as success (low test error, reliance measured by randomization, response at a training optimum, or a minimum-norm minimizer), and in their limits (finite sampling, infinite width, or a closed-form choice among minimizers). This page does not find in these papers a single criterion covering all these settings, and treats that absence as the gap the question leaves open.

## What is known

**Equal predictive power does not imply equal learned reliance.** Shah et al. study a pair of features that each predict the label perfectly and have different complexity: on the linear-slab-noise dataset, a linear coordinate and a 3-slab coordinate both determine the label exactly. A one-hidden-layer ReLU network with a fixed random readout, small Gaussian initialization and linear hinge loss, trained by mini-batch gradient descent for a constant number of iterations, puts weight of order $1/\sqrt{k}$ on the linear coordinate and leaves the 3-slab coordinate and the noise coordinates small relative to it:

![[Mini-batch gradient descent on LSN learns only the linear coordinate]]

The theorem is specific to the LSN data, hinge loss, one hidden layer and fixed output weights; both coordinates have equal predictive power and differ in shape. The empirical companion reports the same exclusive reliance on the synthetic LMS-5 and MS-(5,7) data, whose features are equally predictive, and on MNIST-CIFAR, where the CIFAR block is almost fully predictive of the label (GoogLeNet attains 95.4% accuracy on the CIFAR binary classification task), across fully connected, convolutional and recurrent models and across optimizers and regularizers tested in the appendix:

![[Trained models rely exclusively on the simplest of several predictive features]]

The source reports that sample size and model architecture do not present obstacles to learning the complex features, and that removing the simplest feature lets the same models rely on the complex ones and attain $100\%$ accuracy. The experiments do not report the loss function in their training appendix, so the empirical result records the objective as unreported.

**Low-dimensional reliance can be proved in the rich regime.** On the independent features model of [[morwani2023simplicity]], one coordinate is linearly separable with a margin, the other coordinates are not linearly separable, and at least one other coordinate still perfectly predicts the label. For an infinite-width one-hidden-layer ReLU network under rich initialization and cross-entropy loss, assuming the gradient flow converges and satisfies the source's technical convergence conditions, the limiting network is a function of the linearly separable coordinate alone:

![[Gradient flow on a one-hidden-layer network with independent features relies only on a linearly separable coordinate]]

The theorem says the limiting network depends only on the linearly separable coordinate even when another coordinate also determines the label. The result is asymptotic in width, conditional on convergence, and restricted to one hidden layer; the source also proves a lazy/NTK analogue for a point-mass dataset.

**Strengthening a feature can lower the learned response to a weaker one.** [[pezeshki2021gradient]] names [[Gradient starvation]] and analyzes a binary task with two coupled feature directions of unequal strength in a deep network linearized around its Gaussian initialization. In the infinite-width limit, under ridge-regularized cross-entropy loss, the response to the weaker feature at the training optimum decreases as the squared strength of the stronger feature grows:

![[A stronger feature starves the response to a weaker feature under cross-entropy]]

The theorem is about a two-feature linearized model and the response at a stationary optimum, not a finite-time trajectory, and the source proves the two-feature case while stating that the rationale extends pairwise to higher dimensions. It gives a mechanism for why a stronger feature can crowd out a weaker one even when both carry signal: the coupling in the feature directions makes the learned response depend negatively on the stronger feature's strength.

**An easier feature can beat a more predictive one, and suppression is not limited to supervised classification.** On the Binary Features dataset, the label is generated from an easy linear feature and a difficult XOR feature; the difficult feature has fixed predictivity 0.9 while the easy feature's predictivity is swept from chance to perfect. A five-layer leaky-ReLU multilayer perceptron trained by full-batch gradient descent on cross-entropy relies on the easy feature before the two features are equally predictive, and uses the difficult feature less as the easy feature becomes more predictive:

![[An easier feature can suppress a more predictive difficult feature]]

The source reports that in this case the model appears to trade off predictivity for ease of learning; the experiment is empirical, uses one architecture and optimizer, and does not report an initialization. In a self-supervised setting, [[chen2021intriguing]] constructs datasets in which several features are shared across the two augmented views of an example. On these datasets, easy shared features suppress competing shared features in contrastive learning, and a few bits of random-bit features can fully prevent learning of image features:

![[Easy shared features can suppress competing features in contrastive learning]]

The suppression is measured by linear evaluation on the competing feature. The source reports that the effect persists across different contrastive losses, batch sizes and momentum-contrast memory, while having little effect on a generative VAE objective, and that the analogous effect in supervised learning is suggested but has a different form; the evidence is empirical.

**A minimum-norm solution can suppress a class feature by capacity.** In a sparse-coding model with orthonormal latent features, independent augmentation noise and a linear representation, [[xue2023which]] studies the minimum-norm global minimizer of the unsupervised spectral contrastive loss. When the embedding dimension is at most the number of features and the class feature's squared strength is not among the $r$ largest elements of the variance tuple $\Lambda=[1,\psi_1^2,\psi_2^2,\psi_3^2/(\kappa-2),\dots,\psi_\kappa^2/(\kappa-2)]$ (which includes $1$ and the scaled feature variances), then with probability $1-o(1)$ both hold: there exists a global minimizer that does learn the class feature, and the minimum-norm minimizer has zero weight along the class feature:

![[Minimum-norm contrastive minimizers drop a class feature when easier features fill the embedding]]

This result is not a finite-time statement about gradient descent: it selects the minimum-norm minimizer among global minimizers and shows that its low-norm preference drops a class feature when easier or higher-variance features can fill the embedding. The source reports gradient-descent experiments consistent with the threshold and discusses increasing embedding dimension as a mitigation.

**Without coupling a weaker feature is late and not lost.** In softmax regression on orthonormal class means, the equation of each class contains its own frequency and no other class. A rare class is then learned after a time inverse to its frequency, however frequent the others are ([[In softmax regression on orthonormal class means a class is learned after a time inverse to its frequency]]). Nothing couples the features in this model, and nothing is suppressed. When a network and its teacher are as wide as the input dimension, many neurons compete for many teacher neurons of equal weight, and the estimated time until single neurons align is longer by a factor of the width than for one neuron with one target ([[The specialization time of a network as wide as its input grows as a power set by the first higher Hermite coefficient]]).

> [!notation]
> - $\Lambda$ — the tuple $[1,\psi_1^2,\psi_2^2,\psi_3^2/(\kappa-2),\dots,\psi_\kappa^2/(\kappa-2)]$.
> - $\psi_k$ — the strength of feature $k$.
> - $\kappa$ — the number of latent features.
> - $r$ — the output dimension of the linear model.

## What a solution would have to show

The sources below do not state a single result that settles the question across these settings, and they use different criteria for success: the LSN theorem of [[shah2020pitfalls]] bounds the learned weights after a constant number of iterations of mini-batch gradient descent, the rich-regime theorem of [[morwani2023simplicity]] describes a limiting gradient-flow predictor, [[pezeshki2021gradient]] describes the response at a stationary optimum of a linearized model, and [[xue2023which]] selects a minimum-norm minimizer. The restrictions stated by each source differ as well: the LSN theorem is for LSN data, one hidden layer with fixed output weights and hinge loss; the rich-regime theorem is for an infinite-width one-hidden-layer ReLU network under rich initialization, conditional on convergence of gradient flow and on bounded density and support; Theorem 2 of [[pezeshki2021gradient]] is for two coupled features in a linearized network; the Binary Features experiment of [[hermann2020what]] is empirical with a five-layer MLP and full-batch gradient descent; the experiments of [[chen2021intriguing]] are empirical and contrastive, with the supervised analogue only suggested; and Theorem 5.1 of [[xue2023which]] concerns the minimum-norm global minimizer of a linear model on sparse-coding data with limited embedding space, not finite-time SGD. The source also reports gradient-descent experiments consistent with that threshold.

## Approaches tried

**Coordinate and complexity models.** [[shah2020pitfalls]] builds synthetic datasets with one-dimensional blocks of differing piecewise-linear complexity and proves the LSN theorem for one-hidden-layer ReLU networks trained with hinge loss by mini-batch gradient descent. It also provides the empirical demonstration of extreme simplicity bias across architectures, optimizers and image-based concatenated data. Its theorem compares a linear and a 3-slab coordinate that both predict the label perfectly, while Section 5 and Appendix D report experiments on ^LMS-7 where the linear coordinate has 95% predictive power and the 7-slab coordinates have 100%. The empirical result does not report the loss function in the training appendix.

**Infinite-width feature-learning limits.** [[morwani2023simplicity]] proves low-dimensional reliance for rich-regime gradient flow on an independent-features model, conditional on convergence and in the infinite-width limit, and gives an analogous lazy-regime result for a point-mass dataset. The theorem is asymptotic in width, about gradient flow and for one hidden layer; the paper's Section 4.4 and Appendix B report finite-width, finite-time experiments, including effective-rank evolution for depth-2 and depth-3 ReLU networks.

**Linearized gradient dynamics and gradient starvation.** [[pezeshki2021gradient]] defines gradient starvation, proves the two-feature response comparison in the linearized cross-entropy model, and proposes spectral decoupling as a mitigation. It stops at a stationary optimum of a linearized network with two coupled features; it does not prove convergence along the trajectory or the higher-dimensional pairwise extension, which it states as a rationale.

**Empirical reliance and feature suppression across objectives.** [[hermann2020what]] constructs controlled easy-versus-difficult features and sweeps predictivity to show the trade-off empirically. [[chen2021intriguing]] constructs competing shared features for contrastive learning and reports suppression and complete prevention across several contrastive losses and datasets. Both measure reliance or representation quality rather than prove a general training theorem; they also use different definitions of a feature and of suppression.

**Minimum-norm analysis of contrastive representations.** [[xue2023which]] replaces the training trajectory by the minimum-norm global minimizer of a linear contrastive model and identifies a capacity-driven suppression threshold. It proves when the minimum-norm minimizer drops the class feature and reports numerical checks with gradient descent and nonlinear networks, but the theorem is about that selected minimizer, not about finite-time SGD.
