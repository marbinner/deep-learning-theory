---
type: paper
title: "The Implicit and Explicit Regularization Effects of Dropout"
authors: [Colin Wei, Sham Kakade, Tengyu Ma]
year: 2020
venue: "Proceedings of the 37th International Conference on Machine Learning (ICML 2020)"
arxiv: "2002.12915"
summary: "Shows that dropout has two regularization effects, an explicit one from the modified expected training objective and an implicit one from the noise of the update, and disentangles them by averaging k noise samples per update."
review: draft
---

## What it shows

Let $F$ be the output of the network as a function of its weights $W$, and $h_i$ the $i$-th hidden layer of the network, so that $F_i$ is the composition of the layers after it and $h_i(x)$ its activations at one training example.

> [!notation]
> - $F$ — the output of the network, the quantity the loss is applied to.
> - $h_i$ — the activations of layer $i$ at one training example.

- Dropout has an explicit regularization effect, the difference between the expected training objective with dropout and without it (Section 3), and an implicit one from the stochasticity of the update: training with $k$ averaged noise samples per update, `Dropout_k`, degrades validation performance as $k$ grows although the expected objective does not change (Figure 1), and adding noise back with the covariance of the single-sample gradient recovers the performance of standard dropout (Figure 2).
- The explicit regularizer of node dropout on layer $i$, to second order in the perturbation (Eq. 4.4), is the Jacobian of the output with respect to the layer, measured in the Hessian of the loss with respect to the output and weighted by the squared activations: the sum over layers of the inner product of the transposed Jacobian times the output Hessian times the Jacobian with the diagonal matrix of the squared activations. For cross-entropy loss this places stronger emphasis on output classes that the model believes are plausible but not certain.
- The implicit regularizer is the update noise, the gradient of the loss Jacobian applied to the dropout perturbation (Eq. 4.6); injecting it into `Dropout_k` updates matches standard dropout for $k = 2, 4, 8$ (Figure 4).
- The two analytic regularizers together can replace dropout: on Penn Treebank and WikiText-2 with LSTMs, the combination matches the validation perplexity of standard dropout (Figure 5); on Penn Treebank the loss Hessian in the explicit regularizer is necessary, since replacing it with the identity performs like L2 regularization (Section 5.2).
- A generalization bound for cross-entropy loss on linear models (Theorem 4.1): with probability $1-\delta$ over the training examples, for every weight matrix $W$ whose transpose has $\ell_{2,1}$ norm, the sum of the row norms of $W$, bounded by $A$, the population loss exceeds $1.01$ times the empirical loss by a bound whose terms are scaled by the mean norm of the loss Jacobian and the mean trace of the loss Hessian, rather than by a power of the norm of the weights alone.

> [!notation]
> - $\delta$ — the confidence level of the bound, a number in $(0,1)$; it is not a dropout probability.
> - $A$ — the bound on the $\ell_{2,1}$ norm of the transpose of the weight matrix in the statement of the bound.
- The importance of the implicit effect depends on the data set size: on WikiText-103 with Transformer-XL the gap between `Dropout_1` and `Dropout_4` all but disappears, while at one fifth of the data it remains (Table 2).

## Limits

- The derivations of the analytic regularizers are Taylor expansions in the dropout perturbation; the paper acknowledges that the expansion may need care when the dropout probability is large (footnote 4 of Section 4.1).
- The generalization bound is for linear models with cross-entropy loss, with the loss truncated at a bound; it is offered as support for the form of the regularizers, not as a bound for deep networks with dropout.
- The experiments are language modelling on Penn Treebank, WikiText-2 and WikiText-103 with LSTM, Transformer-XL and QRNN architectures; the claim that the regularizers replace dropout is measured there, not proved for networks in general.
- The paper studies node dropout and says its analysis extends to variants such as DropConnect, but the experiments use node dropout together with DropConnect on the weight matrices.