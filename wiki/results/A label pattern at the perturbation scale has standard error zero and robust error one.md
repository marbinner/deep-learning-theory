---
type: result
summary: On the uniform interval with labels alternating at the scale of the perturbation radius, the Bayes classifier has standard error 0 and robust error 1, while a constant classifier has errors 1/2 and is robustly optimal.
rigor: proved
kind: proposition
provenance: published
source: "[[zhang2019theoretically]]"
locator: "Section 2.4, Eq. (2) and Table 1"
assumes: ["[[Alternating labels at the scale of the perturbation radius]]"]
uses: ["[[Robust classification error]]"]
independent-of: [algorithm, architecture, initialization, objective, regime]
quantity: ["[[Robust classification error]]"]
review: draft
---

On the distribution of [[Alternating labels at the scale of the perturbation radius]], with perturbations of radius $\varepsilon$ on $[0,1]$, the Bayes optimal classifier has standard classification error $0$ and robust classification error $1$. The classifier that always predicts the positive label has standard error $1/2$, boundary error $0$ and robust error $1/2$, which is the least robust error over all classifiers.

> [!notation]
> - $\varepsilon$ — the perturbation radius, which is also the width of each label interval.
> - $\beta$ — the robust classification error of a classifier.
> - $\beta_{\mathrm{std}}$ — the standard classification error of a classifier.

```quote
See Figure 2 for the visualization of $\eta(x)$. We consider two classifiers: a) the Bayes optimal classifier $\textup{{sign}}(2\eta(x)-1)$; b) the all-one classifier which always outputs “positive.” Table 1 displays the trade-off between natural and robust errors: the minimal natural error is achieved by the Bayes optimal classifier with large robust error, while the optimal robust error is achieved by the all-one classifier with large natural error.

Figure 2: Counterexample given by Eqn. (2).

Table 1: Comparisons of natural and robust errors of Bayes optimal classifier and all-one classifier in example (2). The Bayes optimal classifier has the optimal natural error while the all-one classifier has the optimal robust error.

Bayes Optimal Classifier
All-One Classifier

$\mathcal{R}_{\mathrm{nat}}$
0 (optimal)
1/2

$\mathcal{R}_{\text{bdy}}$
1
0

$\mathcal{R}_{\mathrm{rob}}$
1
1/2 (optimal)
```

## Proof

In the source, Section 2.4, Eq. (2) and Table 1. The Bayes classifier follows the alternating labels and is right on every input without an adversary; every input lies within distance $\varepsilon$ of the opposite label interval, so the adversary can move it to an input classified as the opposite label and the robust error is one. The constant classifier predicts the same label everywhere, so it has no decision boundary and its boundary error is zero; it errs on one of the two equally likely labels, and Table 1 records its robust error $1/2$ as optimal.

## Remarks

- The example is a deterministic label pattern whose alternation scale is the perturbation radius. Without an adversary the labels are perfectly learnable; with an adversary of radius $\varepsilon$, any classifier that follows the labels is wrong on every input, while the constant classifier trades half its clean accuracy for robust error $1/2$.
- The source writes the conditional positive-label probability as `\eta(x)` and the errors as `\mathcal{R}_{\mathrm{nat}}` and `\mathcal{R}_{\mathrm{rob}}`; its Bayes optimal classifier is `sign(2 eta(x) - 1)` and its all-one classifier always outputs positive.
- This is the toy distribution of [[zhang2019theoretically]]; the trade-off is proved for another distribution by [[tsipras2019robustness]] in [[Any classifier with high standard accuracy has low robust accuracy on the model with weakly correlated features]].
