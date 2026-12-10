---
type: definition
kind: object
summary: The training setting in which the last-layer feature of every training example is a free variable, optimized jointly with the last-layer classifier and the bias.
source: "[[mixon2022neural]]"
locator: "Section 2"
models: ["[[Unconstrained features model]]"]
review: draft
---

Consider a classification problem with $C$ classes, one-hot labels $y_{i,c} \in \mathbb{R}^C$ for the training examples, and a last-layer classifier $W^{(L)} \in \mathbb{R}^{C \times m}$ with bias $b^{(L)} \in \mathbb{R}^C$. The **unconstrained features model** replaces every layer below the last one by a free variable: the last-layer feature $h_{i,c} \in \mathbb{R}^m$ of every training example is itself a variable of training, and training minimizes the empirical loss over the features, the classifier and the bias jointly,

$$\min_{\{h_{i,c}\},\, W^{(L)},\, b^{(L)}} \; \frac{1}{CN} \sum_{c=1}^{C} \sum_{i=1}^{N} \ell\!\left(W^{(L)} h_{i,c} + b^{(L)},\, y_{i,c}\right),$$

possibly with a penalty on the variables. Nothing restricts the features except their dimension $m$, so every value of $h_{i,c}$ is a candidate and the optimizer chooses among all of them.

```quote
In this paper, we take this to an extreme of sorts by considering the following unconstrained features model: [...] Under the reasonable assumption that $x_{i}\neq x_{j}$ whenever $i\neq j$, then we may represent $\mathcal{H}$ by the matrix space $\mathbb{R}^{p\times CN}$; explicitly, we identify $\mathcal{I}$ with $[CN]$, and the $i$th column of $H\in\mathbb{R}^{p\times CN}$ is given by $h(x_{i})$. [...] Note that feature maps in the unconstrained features model are only defined over the training set, while feature maps that are typically trained in practice are defined over all of $\mathbb{R}^{d}$. [...] Of course, such a choice of $\mathcal{H}$ has no hope of generalizing to a test set, but we will find that it facilitates the study of neural collapse.
```

> [!notation]
> - $C$ — the number of classes.
> - $c$ — the index of a class.
> - $N$ — the number of training examples in a class.
> - $h$ — a last-layer feature vector.
> - $\bm{H}$ — the matrix of all last-layer features, as [[zhu2021geometric]] write it.

## Remarks

- The three sources take the free-feature setting in three forms, on different regularities. [[mixon2022neural]] write the features as the matrix $H \in \mathbb{R}^{p \times CN}$, with the feature dimension `p`, and assume balanced classes. [[zhu2021geometric]] write them as $\bm{H} \in \mathbb{R}^{d \times N}$ with the feature dimension `d` and the number of classes `K`, assume balanced classes, and add the bias and weight decay. [[fang2021exploring]] write the penalty as constraints on the average squared norms of the classifier rows and of the features, and omit the bias; their form is the [[Layer-peeled model]], and it allows the class sizes to differ.
- The loss and the penalty are part of the setting a result states, not part of this definition: [[zhu2021geometric]] take the [[Cross-entropy loss|cross-entropy loss]] with [[Weight decay on the classifier, the features and the bias|weight decay on the classifier, the features and the bias]], and [[mixon2022neural]] the [[Squared loss|squared loss]] with no penalty.
- The features are defined only on the training set: a feature map of the model says nothing about a new input. The model does not say that the layers below the last can be replaced by arbitrary features on every input; [[zhu2021geometric]] note that the assumption that a network can produce arbitrary features "implicitly requires a good optimization landscape in training the peeled-off layers", and [[fang2021exploring]] say their derivation of the layer-peeled model "lacks rigor".
