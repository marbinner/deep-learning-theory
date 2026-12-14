---
type: definition
kind: object
title: "Random features model (definition)"
summary: A two-layer network with a fixed random first layer, whose output weights are fitted by ridge regression.
axis: [architecture, objective]
source: "[[mei2022generalization]]"
locator: "Eqs. (1) and (2)"
models: ["[[Random features model]]"]
review: draft
---

Draw weights $w_1, \dots, w_m \in \mathbb{R}^d$ independently from a fixed distribution and do not train them: which distribution the weights have is a condition of their own, stated in a note of its own. The **random features model** is the function

$$f(x; a) = \frac{1}{\sqrt{m}} \sum_{j=1}^{m} a_j \, \varphi(w_j^\top x),$$

with activation $\varphi$ and trainable coefficients $a \in \mathbb{R}^m$. The coefficients are fitted to $n$ training points by ridge regression,

$$\hat a = \arg\min_a \; \frac{1}{n} \sum_{i=1}^{n} \bigl(y_i - f(x_i; a)\bigr)^2 + \lambda \lVert a \rVert^2 ,$$

which has one minimizer for every $\lambda > 0$. At a fixed number of features, samples and input dimension, letting $\lambda \to 0$ afterwards turns it into the [[minimum-norm least squares estimator]] of the features; the source of this definition draws its theorems with $\lambda > 0$ fixed while the three sizes grow, and takes its ridgeless limit only afterwards, which Remark 1 of the source says need not be the risk of that interpolant.

```quote
More precisely, we consider the problem of learning a function $f_{d}\in L^{2}(\mathbb{S}^{d-1}(\sqrt{d}))$ on the $d$-dimensional sphere. [...] We are given i.i.d. data $\{({\bm{x}}_{i},y_{i})\}_{i\leq n}\sim_{iid}\mathbb{P}_{{\bm{x}},y}$, where ${\bm{x}}_{i}\sim_{iid}{\rm Unif}(\mathbb{S}^{d-1}(\sqrt{d}))$ and $y_{i}=f_{d}({\bm{x}}_{i})+\varepsilon_{i}$, with $\varepsilon_{i}\sim_{iid}\mathbb{P}_{\varepsilon}$ independent of ${\bm{x}}_{i}$. [...] We fit these training data using the random features (${\rm RF}$) model, which is defined as the function class

$\displaystyle{\mathcal{F}}_{{\rm RF}}({\bm{\Theta}})=\Big\{f({\bm{x}};{\bm{a}},{\bm{\Theta}})\equiv$
$\displaystyle~\sum_{i=1}^{N}a_{i}\sigma(\langle{\bm{\theta}}_{i},{\bm{x}}\rangle/\sqrt{d}):\;\;\;a_{i}\in\mathbb{R}\,\,\forall i\in[N]\Big\}\,.$

(1)

Here, ${\bm{\Theta}}\in\mathbb{R}^{N\times d}$ is a matrix whose $i$-th row is the vector ${\bm{\theta}}_{i}$, which is chosen randomly, and independent of the data. [...]

We learn the coefficients ${\bm{a}}=(a_{i})_{i\leq N}$ by performing ridge regression

$\displaystyle\hat{\bm{a}}(\lambda)=\argmin_{{\bm{a}}\in{\mathbb{R}}^{N}}\left\{\frac{1}{n}\sum_{j=1}^{n}\Big(y_{j}-\sum_{i=1}^{N}a_{i}\sigma(\langle{\bm{\theta}}_{i},{\bm{x}}_{j}\rangle/\sqrt{d})\Big)^{2}+\frac{N\lambda}{d}\,\|{\bm{a}}\|_{2}^{2}\right\}\,.$

(2)

The choice of ridge penalty is motivated by the connection to kernel ridge regression, of which this method can be regarded as a finite-rank approximation. [...]

We are interested in the ‘prediction’ or ‘test’ error (which we will also call ‘generalization error,’ with a slight abuse of terminology), that is the mean square error on predicting $f_{d}({\bm{x}})$ for ${\bm{x}}\sim{\rm Unif}(\mathbb{S}^{d-1}(\sqrt{d}))$ a fresh sample independent of the training data ${\bm{X}}=({\bm{x}}_{i})_{i\leq n}$, noise ${\bm{\varepsilon}}=(\varepsilon_{i})_{i\leq n}$, and the random features ${\bm{\Theta}}=({\bm{\theta}}_{a})_{a\leq N}$:

$\displaystyle R_{\rm RF}(f_{d},{\bm{X}},{\bm{\Theta}},\lambda)=\mathbb{E}_{{\bm{x}}}\Big[\Big(f_{d}({\bm{x}})-f({\bm{x}};\hat{\bm{a}}(\lambda),{\bm{\Theta}})\Big)^{2}\Big]\,.$

(3)
```

> [!notation]
> - $a$ — the trainable coefficients, one for each feature; $\hat a$ is their fitted value.

## Remarks

Papers normalize the model differently, and the form above is this wiki's. [[mei2022generalization]] write `N` for the number of features, omit the factor $1/\sqrt{m}$, scale the argument of the activation by $1/\sqrt{d}$ with weights of norm $\sqrt{d}$ drawn uniform on that sphere, and write the penalty as $(m\lambda/d) \lVert a \rVert^2$. The two formulas describe the same predictors: multiplying the coefficients of the form above by $\sqrt{m}$ turns them into the form of the source, and its penalty $(m\lambda/d) \lVert a \rVert^2$ is the penalty of the form above with $\lambda$ rescaled by $d/m$. The distribution of the weights is a condition of its own and is not part of the model: the source of this definition takes it uniform on the sphere of radius $\sqrt{d}$ ([[first-layer weights uniform on the sphere]]), and other sources take it Gaussian ([[gaussian first-layer weights]], [[gaussian feature matrix]]).
