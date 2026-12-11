---
type: definition
kind: procedure
family: regularizer
aliases: [Label smoothing regularization, LSR]
summary: "A regularizer that replaces the one-hot training label with a mixture of it and a fixed distribution over the classes."
axis: objective
source: "[[szegedy2016rethinking]]"
locator: "Section 7"
penalizes: "The deviation of the predicted distribution from a fixed distribution over the classes, uniform in the source's experiments: the one-hot target is mixed with it, so every target probability stays positive, and the loss becomes a weighted sum of the ordinary cross-entropy and the cross-entropy of the prediction with it."
stochastic: no
review: draft
---

**Label smoothing**, also called label-smoothing regularization (LSR), trains a classifier against a target distribution that mixes the one-hot label of a training example with a fixed distribution over the classes, independent of the example. Let $C$ be the number of classes, $y$ the label of the example, $u$ the fixed distribution and $\varepsilon$ the smoothing parameter, the weight of $u$ in the mixture. The target of the example is

$$q_\varepsilon(k) = (1-\varepsilon)\,\mathbf{1}\{k = y\} + \varepsilon\, u(k), \qquad k = 1, \dots, C,$$

and the example's loss is the [[Cross-entropy loss|cross-entropy]] of the model's prediction with $q_\varepsilon$ in place of the one-hot label. With $u$ uniform, $u(k) = 1/C$, and $r_k$ the predicted probability of class $k$, that loss is

$$(1-\varepsilon)\,\ell(\hat y, y) - \frac{\varepsilon}{C}\sum_{k=1}^{C}\log r_k ,$$

the ordinary cross-entropy plus the cross-entropy with the uniform distribution, with weights $1-\varepsilon$ and $\varepsilon$, so that the objective penalizes predictions that depart from uniform. Every target probability is at least $\varepsilon/C$, so a prediction that puts all its probability on one class has a large cross-entropy, which is the source's account of why the largest logit cannot become much larger than all the others.

```quote
We propose a mechanism for encouraging the model to be less confident. While
this may not be desired if the goal is to maximize the log-likelihood of
training labels, it does regularize the model and makes it more adaptable. The
method is very simple. Consider a distribution over labels $u(k)$, independent of the training example $x$, and a smoothing parameter $\epsilon$.
For a training example with ground-truth label $y$, we
replace the label distribution $q(k|x)=\delta_{k,y}$ with

$$q^{\prime}(k|x)=(1-\epsilon)\delta_{k,y}+\epsilon u(k)$$

which is a mixture of the original ground-truth distribution $q(k|x)$ and the
fixed distribution $u(k)$, with weights $1-\epsilon$ and $\epsilon$,
respectively. This can be seen as the distribution of the label $k$ obtained as
follows: first, set it to the ground-truth label $k=y$; then, with probability
$\epsilon$, replace $k$ with a sample drawn from the distribution $u(k)$. We
propose to use the prior distribution over labels as $u(k)$. In our experiments,
we used the uniform distribution $u(k)=1/K$, so that

$$q^{\prime}(k)=(1-\epsilon)\delta_{k,y}+\frac{\epsilon}{K}.$$

We refer to this change in ground-truth label distribution as label-smoothing regularization, or LSR.
```

> [!notation]
> - $q_\varepsilon(k)$ — the smoothed target probability of class $k$ for an example with label $y$.
> - $u$ — the fixed distribution over the classes that the target is mixed with, independent of the example; the source uses the uniform distribution.
> - $\varepsilon$ — the smoothing parameter: the weight of $u$ in the target.
> - $r_k$ — the predicted probability of class $k$: the softmax of the scores $\hat y_k$.

## Remarks

- The source writes the loss for a general target distribution as the negative sum over the classes of the target probability times the logarithm of the predicted probability of that class (Section 7); for the one-hot target this is the [[Cross-entropy loss]] that the formula above writes $\ell(\hat y, y)$.
- The source writes the smoothed target as `q'(k|x)`, the one-hot distribution it replaces as `q(k|x)=δ_{k,y}`, the smoothing parameter as `ε`, the number of classes as `K`, and the predicted distribution as `p(k|x)`; this note writes them $q_\varepsilon(k)$, $\mathbf{1}\{k=y\}$, $\varepsilon$, $C$ and $r_k$. The symbols $C$ and $\hat y$ are those of [[Cross-entropy loss]].
- The source describes the same target as the distribution obtained by keeping the ground-truth label and replacing it, with probability $\varepsilon$, by a sample drawn from $u$ (Section 7). What training uses is the fixed mixture: the definition draws no random number.
- With $u$ uniform, the source notes that the second term of the loss penalizes the deviation of the prediction from the prior, with relative weight $\varepsilon/(1-\varepsilon)$, and that the deviation could equally be measured by the Kullback–Leibler divergence of the uniform distribution from the prediction (Section 7).
- The source uses $\varepsilon = 0.1$ with $C = 1000$ classes on ILSVRC 2012 (Section 7).
