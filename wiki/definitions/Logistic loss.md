---
type: definition
kind: object
summary: The loss that is the negative logarithm of the probability which the logistic model gives to the correct binary label.
axis: objective
source: "[[ji2019implicit]]"
locator: "Section 1"
review: draft
---

The **logistic loss** on one example with prediction $\hat y$ and label $y \in \{-1, 1\}$ is

$$\ell(\hat y, y) = \log\left(1 + \exp(-y \hat y)\right) .$$

It is the binary cross-entropy loss, and it is a smooth decreasing function of the margin $y \hat y$ with an exponential tail.

```quote
Logistic regression is the task of finding a vector $w\in\mathbb{R}^{d}$ which approximately minimizes the empirical logistic risk, namely

$$\mathcal{R}_{\log}(w)\mathrel{\mathop{\ordinarycolon}}=\frac{1}{n}\sum_{i=1}^{n}\ell_{\log}(\left\langle w,-x_{i}y_{i}\right\rangle)\qquad\textup{with}\quad\ell_{\log}(r)\mathrel{\mathop{\ordinarycolon}}=\ln\mathinner{\left(1+\exp(r)\right)},$$

where $\ell_{\log}$ is the logistic loss.
```

## Remarks

- The source writes the loss with the opposite sign of the margin, as the logarithm of one plus the exponential of the negative margin; this page writes it as a function of the margin, so the signs are reversed.
- The [[smooth decreasing loss with an exponential tail]] of [[soudry2018implicit]] includes the logistic loss.
