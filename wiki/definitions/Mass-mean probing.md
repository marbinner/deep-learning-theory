---
type: definition
kind: procedure
axis: algorithm
summary: A probing procedure that takes as its direction the difference between the mean representation of the positively labelled examples and the mean of the negatively labelled ones, without fitting anything.
source: "[[marks2024geometry]]"
locator: "Section 5.1"
assumes: ["[[Probing classifier]]"]
review: draft
---

**Mass-mean probing** takes the direction of a [[Probing classifier|linear probe]] from the two class means of a labelled sample. For a sample $\mathcal{D}$ of representations $x_i$ with binary labels $y_i \in \{0, 1\}$, let $a_{+}$ and $a_{-}$ be the means of the positively and of the negatively labelled representations; the direction is

$$\theta_{\mathrm{mm}} = a_{+} - a_{-},$$

and the probe is the logistic function of the projection on it, $p_{\mathrm{mm}}(x) = \operatorname{sigmoid}(\theta_{\mathrm{mm}}^{\top} x)$. Fitted on data independent and identically distributed to $\mathcal{D}$, the same direction is tilted by the inverse covariance of the centred data, $p^{\mathrm{iid}}_{\mathrm{mm}}(x) = \operatorname{sigmoid}(\theta_{\mathrm{mm}}^{\top} \Sigma^{-1} x)$, which coincides with linear discriminant analysis; the wiki calls $\theta_{\mathrm{mm}}$ the **difference in means** and this variant the **IID mass-mean probe**. Nothing is optimised: the direction is a difference of two averages, so it has no loss, no step size and no epochs.

```quote
A simple alternative to LR which identifies the desired direction in this scenario is to take the vector pointing from the mean of the false data to the mean of the true data. [...] we set ${\bm{\theta}}_{\mathrm{mm}}={\bm{\mu}}^{+}-{\bm{\mu}}^{-}$ where ${\bm{\mu}}^{+},{\bm{\mu}}^{-}$ are the means of the positively- and negatively-labeled datapoints, respectively. [...] Concretely this means setting $p_{\mathrm{mm}}^{\mathrm{iid}}({\bm{x}})=\sigma({\bm{\theta}}_{\mathrm{mm}}^{T}\Sigma^{-1}{\bm{x}})$ where $\Sigma$ is the covariance matrix of the dataset [...] this coincides with performing linear discriminant analysis (Fisher, 1936).
```

> [!notation]
> - $a_{+}$ and $a_{-}$ — the mean representation of the positively and of the negatively labelled examples of the probing sample. The source writes both in bold, with a superscript plus and minus.
> - $\operatorname{sigmoid}$ — the logistic function, $t \mapsto 1/(1 + \mathrm{e}^{-t})$. The source writes it with the letter the wiki gives to a standard deviation.
> - $\theta_{\mathrm{mm}}$ — the mass-mean direction: the difference of the two means. The source writes it in bold.
> - $p_{\mathrm{mm}}$ — the mass-mean probe: the logistic function of the projection of a representation on $\theta_{\mathrm{mm}}$.

## Remarks

The source writes the logistic function with the letter the wiki gives to a standard deviation, and the two class means with the letter the wiki gives to the mean of a distribution; this note writes the function $\operatorname{sigmoid}$, as [[Bradley-Terry model of preferences]] does, and the means $a_{+}$ and $a_{-}$, to keep them distinct from the symbol the wiki gives to a mean.

The source motivates the procedure by a failure of logistic regression: where the property is represented along a direction $\theta_t$ and another feature along a direction $\theta_f$ that is not orthogonal to it, logistic regression on separable data converges to the maximum-margin separator, which turns away from $\theta_t$ to reduce the interference from $\theta_f$ ([[marks2024geometry]], Section 5.1). The paper proves that, given infinite data and a homoscedasticity assumption, for Gaussian data the IID variant $\Sigma^{-1}\theta_{\mathrm{mm}}$ is proportional to the direction logistic regression finds, so the two agree on the decision boundary and differ in whether the direction they report tracks the feature (Appendix F).

A difference in means is the direction that [[Activation steering]] and [[Contrastive activation addition]] use as their steering vector, and it is the direction the difference-in-means results of [[Linear representation hypothesis]] compare with the directions a probe fitted by maximum margin finds. The two are the same construction seen from two sides: one as a probe direction, the other as the vector added to an activation.

The direction is not the only choice. Contrast-consistent search finds a direction from contrast pairs without labels, and logistic regression finds the maximum-margin one; which of the three is more causal in the model's output is a question the source answers by intervention, not by accuracy ([[marks2024geometry]], Section 6).