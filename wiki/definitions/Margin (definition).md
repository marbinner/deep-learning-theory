---
type: definition
kind: quantity
aliases: [margin of a linear classifier]
summary: "The gap between the output of a linear predictor and the sign of its label: how far the input lies from the separating hyperplane, in units of the norm of the weight vector."
source: "[[bartlett2017spectrally]]"
locator: "Section 1 and Section 3.1"
review: draft
---

Let the margin of one training example be the symbol $u$ that the wiki's [[Exponential loss]] uses for it. Let the labels be $y_i \in \{-1, 1\}$ and let the predictor be a [[Linear predictor|linear predictor]] $w^\top x$ with weight vector $w$. The **margin** of the training example $(x_i, y_i)$ is

$$u_i = y_i w^\top x_i ,$$

and the **margin of the classifier** on the training sample is the smallest of them,

$$u_{\min} = \min_{1 \le i \le n} y_i w^\top x_i .$$

An example is classified correctly with a margin of at least $u_{\min}$ when $u_{\min} > 0$, and the classifier is wrong on exactly those examples whose margin is not positive. The margin is the distance of the input from the separating hyperplane $\{x : w^\top x = 0\}$ measured in units of the norm of the weight vector: the distance of $x_i$ from that hyperplane is $y_i w^\top x_i / \lVert w \rVert$, so $u_i / \lVert w \rVert$ is that distance and $u_{\min} / \lVert w \rVert$ is the smallest of them, which is the quantity the [[Maximum-margin classifier]] maximizes.

```quote
The margin, then, measures the gap between the output for the correct label and other labels, meaning $f(x)_{y}-\max_{j\neq y}f(x)_{j}$.
```

> [!notation]
> - $u_{\min}$ — the smallest margin on the training sample.

## Remarks

- The definition fixes the predictor and not the classifier: for a [[Linear predictor|linear predictor]] with labels in $\{-1, 1\}$ the predicted class is the sign of the output, so the example is classified correctly exactly when $u_i > 0$ ([[Linear predictor]], Remarks).
- The margin is not a property of the classifier alone but of the classifier and the sample: multiplying $w$ by a positive constant multiplies every margin by that constant and changes no prediction, which is why the ratio $u_{\min} / \lVert w \rVert$ is the scale-free quantity and why the [[Smoothed normalized margin]] divides by a power of the norm of the parameters.
- The source states the margin for a multiclass network output, the gap between the output for the correct label and the largest other output, $f(x)_{y}-\max_{j\neq y}f(x)_{j}$ (Section 1 of the source, and the margin operator of Section 3.1); the binary form $u_i = y_i w^\top x_i$ that this note states is the wiki's specialization of that gap to a linear predictor with labels in $\{-1, 1\}$, in which the second term is absent, and not the quantity the source defines at that locator.
- The margin is what the losses of classification are functions of: the [[Linear hinge loss]] and the [[Hinge loss]] are functions of the shortfall of the margin, the [[Exponential loss]] is the exponential of minus the margin, and the logistic loss is a decreasing function of it.
- The wiki's notation registry has no symbol for this quantity, so the letter of the source's companion definitions is used here: [[Smoothed normalized margin]] and the results on [[Max-margin bias on separable data]] write the margin of one example as `q`, a letter this wiki reserves for a query.