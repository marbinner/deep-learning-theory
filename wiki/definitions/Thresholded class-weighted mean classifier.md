---
type: definition
kind: procedure
axis: algorithm
summary: The classifier that replaces each coordinate of the input by its sign and then applies the weight vector read off from one labelled sample.
source: "[[schmidt2018adversarially]]"
locator: "2.2"
review: draft
---

The **thresholded class-weighted mean classifier** first replaces each coordinate of the input by its sign,

$$T(x)_j = \begin{cases} +1 & \text{if } x_j \ge 0, \\ -1 & \text{otherwise}, \end{cases}$$

and then applies the [[Class-weighted mean classifier|class-weighted mean classifier]] fitted to one labelled sample: with $\hat w = y\,x$ for a single training pair $(x,y)$, the classifier is $f(x) = \mathrm{sign}\bigl(\hat w^\top T(x)\bigr)$. For an input in $\{\pm 1\}^d$ and a perturbation of radius below one, the thresholding undoes the perturbation exactly, because no coordinate of the input can be moved across zero.

> [!notation]
> - $T$ — the thresholding map: the map that replaces each coordinate of an input by its sign.

```quote
In particular, consider the following thresholding operation $T:\mathbb{R}^{d}\rightarrow\mathbb{R}^{d}$ which is defined element-wise as

$$T(x)_{i}\;=\;\begin{cases}+1&\quad\text{if }x_{i}\geq 0\\
-1&\quad\text{otherwise}\end{cases}.$$
```

## Remarks

- The source notes that for a perturbation radius below one the thresholding operator undoes the action of any $\ell_\infty$-bounded adversary on a point of the hypercube: the image of the perturbation ball is the point itself. That is why one sample suffices for robustness in that model.
- The source reports that an explicit thresholding layer of the same kind, two channels that subtract the radius and apply a rectifier, reduces the number of samples needed for robust accuracy on MNIST, and that it made no significant difference on CIFAR-10.
- This is the same estimator as the [[Class-weighted mean classifier]] with the thresholding put in front; the difference is in which inputs the estimator sees, not in how the weight vector is computed.
