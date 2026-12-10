---
type: paper
title: "Feature Learning in Infinite-Width Neural Networks"
authors: ["Greg Yang", "Edward J. Hu"]
year: 2021
venue: "ICML 2021"
arxiv: "2011.14522"
doi:
summary: "Classifies parametrizations of an MLP by three width-scaling exponents; a stable nontrivial one (tanh or smooth-relu nonlinearity) reaches either a feature-learning limit or a kernel limit; proposes the Maximal Update Parametrization."
review: draft
---

A perceptron of depth $L$ with width $m$ is written so that each weight matrix $W^{(l)}$ enters as $m^{-a^{(l)}} w^{(l)}$, each entry of the trainable parameter $w^{(l)}$ is initialized with variance $m^{-2\beta^{(l)}}$, and the learning rate of stochastic gradient descent is $\eta m^{-c}$: an *abc-parametrization*. The paper proves that such a parametrization is *stable* — activations and logits stay bounded as $m \to \infty$ — exactly when a finite list of inequalities on the exponents holds (Theorem 3.3), and that a *stable* parametrization is *nontrivial*, one in which the function changes, exactly when $a^{(L+1)} + \beta^{(L+1)} + r = 1$ or $2a^{(L+1)} + c = 1$ (Theorem 3.4). Under its Assumption 3.1 that the nonlinearity is tanh or a smooth relu, which the paper says is needed for the classification of abc-parametrizations — for deriving the infinite-width limits its much weaker Assumption H.22 suffices, and its Remark H.15 says the dependence on tanh or $\sigma$-gelu is used to construct the training routine that leads to feature learning when $r = 0$ — among the stable ones a *nontrivial* parametrization either admits feature learning, the last-layer embedding changes by an order-one amount per coordinate, exactly when the [[Stability exponent]] $r = 0$, or is in the kernel regime, training reduces to kernel gradient descent in function space, exactly when $r > 0$, never both (Theorems 3.6, 3.8 and Corollary 3.9). The standard parametrization can only take a learning rate of order $1/m$ without the logits blowing up, and at that rate it is in the kernel regime (Theorem 4.1): it has no feature-learning infinite-width limit. The Maximal Update Parametrization ($\mu$P), with $a^{(1)} = -1/2$, $a^{(l)} = 0$ for hidden layers, $a^{(L+1)} = 1/2$, $\beta^{(l)} = 1/2$ for all layers and $c = 0$, admits feature learning maximally; for one hidden layer it is the mean-field parametrization. The limit is computed by the Tensor Programs technique, and on Omniglot and Word2Vec the $\mu$P limit outperforms both the NTK baselines and finite-width networks.

> [!notation]
> - $a^{(l)}$ — the power of $m$ by which the weight matrix of layer $l$ is divided in the parametrization.
> - $\beta^{(l)}$ — half the exponent of $m$ in the initialization variance of the trainable parameter of layer $l$: the source's $b_l$.
> - $c$ — the power of $m$ by which the learning rate is multiplied: the learning rate is $\eta m^{-c}$.
> - $r$ — the stability exponent of [[Stability exponent]].
> - $\mu$ — the symbol the paper uses for the Maximal Update Parametrization, written $\mu$P.

## Limits

- The theory is for fully connected perceptrons trained by stochastic gradient descent with batch size 1; the paper defines abc-parametrizations and generalizes its results to arbitrary neural architectures in Appendix C, but it states and proves its limits and dichotomy for MLPs in the main text (Section 1). The experiments are Omniglot with first-order MAML and Word2Vec; $\mu$Transfer on Transformers and ResNets is in the follow-up paper [[yang2022tensorprograms]].
- "Feature learning" is defined by the size of the change of the last-layer embedding in the infinite-width limit, not by downstream accuracy; the experiments connect the two empirically.
- The dichotomy assumes the nonlinearity is tanh or a smooth relu (Assumption 3.1), and a linear activation is a counterexample: the paper's Remark 3.12 notes that a nonlinear function-space dynamics cannot be a valid infinite-width limit of an abc-parametrization, so higher-order generalizations of the NTK dynamics are not.

## Remarks

- This is the fourth paper in the Tensor Programs series (the arXiv comment says so); the fifth is [[yang2022tensorprograms]].
- The arXiv record dates the first version 2020-11-30, and the comment says the paper appears in ICML 2021; this note gives the publication year 2021.
- The wiki text of this paper was saved directly from arXiv's HTML rendering because arXiv's export API refused requests; its line numbers are those of that rendering.