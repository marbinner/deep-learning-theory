---
type: assumption
summary: "The binary loss is minus two times the logarithm of the logistic sigmoid of the label times the output, twice the wiki's logistic loss of the margin."
axis: objective
source: "[[qiu2024complexity]]"
locator: "Appendix B.1.2"
review: draft
---

For an example with label $y\in\{-1,+1\}$ and network output $\hat y$, the loss is

$$\ell(\hat y,y)=-2\log\varphi(y\hat y),$$

where $\varphi$ is the logistic sigmoid. It is twice the [[Logistic loss|logistic loss]] of the margin $y\hat y$.

```quote
We use logistic loss

$$\ell(y,\widehat{y})=-2\log(\phi(y\widehat{y}))$$

where $\widehat{y}$ is the output of the model and $y$ is the true label.
```
