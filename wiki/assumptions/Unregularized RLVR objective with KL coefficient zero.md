---
type: assumption
summary: "The RLVR objective maximizes the expected probability of a verifier-accepted correct output with KL coefficient zero, without reference regularization."
axis: objective
source: "[[lochab2026uniform]]"
locator: "Section 2.1 and Section 3.1"
review: draft
---

The RLVR objective uses a correctness verifier that returns 1 for a correct response and 0 otherwise, and maximizes the probability mass the policy places on verifier-accepted correct outputs, with KL coefficient zero. The source says it sets the KL coefficient to zero throughout its analysis and experiments, isolating collapse from the advantage-maximization term rather than reference regularization.

```quote
Throughout our analysis and experiments, we use $\beta=0$, isolating collapse arising from the advantage-maximization term rather than reference regularization.
[...]
In RLVR, correctness is determined by a verifier $R(x,y)\in\{0,1\}$, and the set of verifier-accepted (correct) solutions is
$$\mathcal{Y}^{+}(x)=\{y:R(x,y)=1\}.$$
The RLVR objective maximizes the probability of producing any correct solution:
$$\begin{aligned} J(\pi_{\theta})=\mathbb{E}_{x\sim\mathcal{D}}\mathbb{E}_{y\sim\pi_{\theta}(\cdot|x)}[R(x,y)]=\mathbb{E}_{x\sim\mathcal{D}}\left[\sum_{y\in\mathcal{Y}^{+}(x)}\pi_{\theta}(y|x)\right]\end{aligned}.$$
```

## Remarks

- The source contrasts this unregularized objective with KL-regularized RLVR, whose analysis it attributes to other work (Section 2.1 footnote).
