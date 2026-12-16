---
type: definition
kind: quantity
summary: The average of the per-class error rates of a classifier, the error rate of each class measured over the examples of that class alone.
source: "[[menon2021longtail]]"
locator: "Section 2, Equation 2"
review: draft
---

For a classifier whose scores $\hat y$ label an input as the class with the largest score, the **balanced error** averages the misclassification error over the $C$ classes, each class's error measured over its own conditional distribution of inputs:

$$\mathrm{BER} = \frac{1}{C} \sum_{y=1}^{C} \mathbb{P}\Big(y \notin \arg\max_{y' \in \{1,\ldots,C\}} \hat y_{y'} \,\Big|\, y\Big).$$

> [!notation]
> - $\mathrm{BER}$ — the balanced error of a classifier; the source writes it `$\mathrm{BER}(f)$` and its number of classes `$L$`.
> - $C$ — the number of classes.
> - $\hat y$ — the vector of scores that the model gives to an input; $\hat y_k$ is the score of class $k$.

It is the measure that the fixes on this subject are written against: a predictor that assigns every input to the majority class attains a low misclassification error — the source's own example of why the misclassification error is unsuitable — and its balanced error under the equation above is $1 - 1/C$, since each of the $C-1$ other classes has error rate $1$. The balanced error equals the misclassification error of the classifier under the class-balanced distribution, which reweights each class's examples so that every class weighs the same.

```quote
Here, the misclassification error is not a suitable measure of performance: a trivial predictor which classifies every instance to the majority label will attain a low misclassification error. [...] a natural alternative is the balanced error [...], which averages each of the per-class error rates: $$\mathrm{BER}(f)\stackrel{{\scriptstyle.}}{{=}}\frac{1}{L}\sum\nolimits_{y\in[L]}{\mathbb{P}}_{{x}|{y}}\Big(y\notin{\operatorname{argmax}\nolimits_{y^{\prime}\in\mathscr{Y}}}\,f_{y^{\prime}}({x})\Big).$$
```

## Remarks

- The source calls the balanced error "a natural alternative" and "a common metric in long-tail settings", and notes that it is implicit in a balanced class-probability function $\mathbb{P}^{\mathrm{bal}}(y\mid x) \propto \mathbb{P}(x \mid y)$, in contrast with the misclassification error, which uses the native $\mathbb{P}(y\mid x) \propto \mathbb{P}(y)\,\mathbb{P}(x\mid y)$.
- The definition says nothing about the classifier; every class contributes with weight $1/C$ whatever its frequency in the training data.
- The source writes the per-class probability with the subscript `$\mathbb{P}_{{x}|{y}}$`; this wiki writes the conditioning with `\mid`, and writes the score vector `$f(x)$` as `$\hat y$` and the number of classes `$L$` as `$C$`, as in [[Cross-entropy loss]].
