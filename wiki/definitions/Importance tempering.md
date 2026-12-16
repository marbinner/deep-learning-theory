---
type: definition
kind: procedure
aliases: [IT, Importance tempering loss]
summary: "The training objective of importance tempering: the exponential loss with a per-group temperature multiplying the network output, so that each group is separated by a margin of its own."
axis: [objective, algorithm]
source: "[[lu2022importance]]"
locator: "Section 2.1, Equation after the setup"
review: draft
---

Let the training data be $n$ triples $(x_i, y_i, g_i)$ of an input, a label in $\{-1, 1\}$ and a group, and let $q(x, \theta)$ be the output of a neural network with parameters $\theta$. **Importance tempering** trains by minimizing

$$\mathcal{L}^{\mathrm{IT}}(\theta) = \frac{1}{n} \sum_{i=1}^{n} \exp\bigl(-y_i\, q(x_i, \theta)\, \vartheta_{g_i}\bigr),$$

where $\vartheta_{g_i}$ is the temperature (the source writes it `f[g_i]` and calls it the importance weight) of the group $g_i$ of example $i$ ([[lu2022importance]], Section 2.1). Unlike importance weighting, which multiplies the loss of a group by a weight, tempering multiplies the *output* of the network before the exponential: the loss of each group is the [[exponential loss]] of a margin rescaled by $\vartheta_{g_i}$, so training drives each group to a margin of its own — $1/\vartheta_{g_i}$ in units of the output, as the margin theorem of the source says. The groups are the classes in the label shift setting and the pairs (label, spurious attribute) in the spurious-correlation setting ([[Groups given by label and spurious attribute]], Remark 1 of the source).

```quote
IT modifies the ERM setting by adding temperature parameters for each group in the data: $$\mathcal{L}^{\text{IT}}(\theta)=\frac{1}{n}\sum_{i=1}^{n}\exp(-y_{i}q(x_{i},\theta)f[g_{i}]).$$ where $f[g_{i}]$ is the importance weight of group $g_{i}$. We then train $\theta$ by minimizing $\mathcal{L}^{\text{IT}}$.
```

> [!notation]
> - $q$ — the output of the network on an input, with the source's letter; the wiki writes the output of a model $f(x; \theta)$, and this note keeps $q$ because the source's theorems are stated in it.
> - $\vartheta_{g_i}$ — the temperature of the group $g_i$: the factor by which the output is multiplied inside the exponential, per group; the source writes it `f[g_i]`.
> - $N_g$ — the number of training points of group $g$.

## Remarks

- The source calls the temperature the importance weight and the method the analogue of importance weighting for overparameterized models trained with an exponential-tailed loss (Section 2), but the two act differently: the weight scales the loss of a group, the temperature scales its margin, and only the temperature changes the geometry of the minimum-norm problem that gradient flow reaches (Section 2.2).
- A temperature below one enforces a *larger* margin on its group: the constraint of the minimum-norm problem is $y_i q(x_i, \theta) \ge 1/\vartheta_{g_i}$, so tempering the minority group with $\vartheta < 1$ asks for a margin of $1/\vartheta > 1$ — the source's Theorem 1, which is how tempering "can make the margin requirement on the minority data larger" (its Section 4.2, where the minority multiplier is set below one as a power of the imbalance ratio). Whether this helps or hurts depends on where the temperature goes, the features or the classifier ([[Importance tempering extricates minority collapse when the temperature goes on the classifier]]).
- The source notes that adding a temperature per group was introduced for facial recognition and independently for label shift, and that label shift is the special case in which the groups are the classes (Remark 1).