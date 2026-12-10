---
type: definition
kind: object
summary: The cross-entropy loss plus a penalty that pulls each prediction towards a running average of its earlier values, used to train on noisy labels.
axis: objective
source: "[[liu2020early]]"
locator: "Section 4.2, Eq. (7)"
review: draft
---

**Early-learning regularization** (ELR) is the training objective

$$\mathcal{L}_{\mathrm{ELR}}(\theta) = \mathcal{L}_{\mathrm{CE}}(\theta) + \frac{\lambda}{n} \sum_{i=1}^{n} \log\left(1 - \langle q_i, \tau_i \rangle\right),$$

where $\mathcal{L}_{\mathrm{CE}}$ is the [[cross-entropy loss]] on the training sample, $q_i$ is the vector of predicted class probabilities for example $i$, $\tau_i$ is a target vector for that example computed from earlier predictions, $\lambda$ is the strength of the penalty, and $\langle \cdot, \cdot \rangle$ is the inner product. The term is smallest when a prediction and its target agree and vanishes when they are orthogonal, so that minimizing the objective pushes each prediction towards its target.

> [!notation]
> - $q_i$ — the vector of predicted class probabilities for training example $i$, the softmax of the model's scores.
> - $\tau_i$ — the target vector for example $i$, computed from earlier predictions of the model.
> - $\beta$ — the momentum of the running average of the predictions that forms the target.

```quote
Due to the early-learning phenomenon, we assume that at the beginning of the optimization process the targets do not overfit the noisy labels. ELR exploits this using a regularization term that seeks to maximize the inner product between the model output and the targets,

$$\displaystyle\mathcal{L}_{\text{ELR}}(\Theta)
\displaystyle:=\mathcal{L}_{\text{CE}}(\Theta)+\frac{\lambda}{n}\sum_{i=1}^{n}\log\left(1-\langle\mathbf{p}^{[i]},\mathbf{t}^{[i]}\rangle\right).$$

(7)
```

## Remarks

- The source computes the target as a running average of the model's outputs, $\tau_i(k) = \beta \tau_i(k-1) + (1-\beta) q_i(k)$, with a momentum $\beta$ (Section 4.3, Eq. (10)); it also reports variants that average the weights and use two networks (Section 4.3).
- The source writes the parameter matrix as `\Theta`, the prediction as `\mathbf{p}^{[i]}` and the target as `\mathbf{t}^{[i]}`; this note writes $\theta$, $q_i$ and $\tau_i$, because $p$ is the number of parameters and $t$ is a time in the wiki.
- The logarithm counteracts the exponential of the softmax; the source reports that penalizing the Kullback-Leibler divergence instead overfits the targets (Section 4.2 and Appendix C).
