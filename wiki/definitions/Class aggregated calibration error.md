---
type: definition
kind: quantity
aliases: [CACE]
summary: The class aggregated calibration error of an ensemble on a distribution is the mass-weighted integral over confidence values of the deviation from class-aggregated calibration at each value.
source: "[[jiang2022assessing]]"
locator: "Definition 4.4, Eq. (6)"
uses: ["[[Class-aggregated calibration]]", "[[Ensemble of the runs of a stochastic learning algorithm]]"]
review: draft
---

Let $\tilde h$ be the [[Ensemble of the runs of a stochastic learning algorithm|ensemble]] of a stochastic learning algorithm on a distribution $\mathcal{D}$, with $(X, Y)$ a draw from $\mathcal{D}$. The **class aggregated calibration error** (CACE) of $\tilde h$ on $\mathcal{D}$ is

$$\text{CACE}_{\mathcal{D}}(\tilde h) = \int_{q \in [0,1]} \left| \frac{\sum_{y} \mathbb{P}\bigl(Y = y,\ \tilde h_y(X) = q\bigr)}{\sum_{y} \mathbb{P}\bigl(\tilde h_y(X) = q\bigr)} - q \right| \cdot \sum_{y} \mathbb{P}\bigl(\tilde h_y(X) = q\bigr)\, \mathrm{d}q ,$$

the absolute deviation from [[Class-aggregated calibration|class-aggregated calibration]] at each confidence value $q$, weighted by the mass the ensemble places at that confidence value. The weight alone would integrate to the number of labels, so CACE lies in $[0, K]$ for a $K$-class problem; [[kirsch2022note]] narrows this to $[0, 2]$ by the triangle inequality.

> [!notation]
> - $\text{CACE}_{\mathcal{D}}(\tilde h)$ — the class aggregated calibration error of the ensemble $\tilde h$ on the distribution $\mathcal{D}$.
> - $q$ — a confidence value in $[0, 1]$: the probability the ensemble gives to a label at an input.
> - $N_{\mathcal{B}}$ — the number of bins of the finite-sample estimate of CACE in an experiment, $10$ unless the source says otherwise; the source writes it `N_B`.

```quote
#### Definition 4.4 .

The Class Aggregated Calibration Error (CACE)
of an ensemble $\tilde{h}$ on $\mathscr{D}$ is

$$\text{CACE}_{\mathscr{D}}(\tilde{h})\triangleq{\displaystyle\int_{q\in[0,1]}}{\left|\frac{\sum_{k}p(Y=k,\tilde{h}_{k}(X)=q)}{\sum_{k}p(\tilde{h}_{k}(X)=q)}-q\right|\cdot\sum_{k}p(\tilde{h}_{k}(X)=q)dq.}$$

(6)
```

## Remarks

- The quantity measures how far the ensemble is from [[Class-aggregated calibration]] on $\mathcal{D}$, in the same units as a probability. It differs from the [[Expected calibration error]], which conditions only on the top class: the source notes that top-class calibration is neither stronger nor weaker than class-aggregated calibration (its Appendix B.5), and [[kirsch2022note]] shows the class-wise and class-aggregated errors are equivalent to the adaptive and static calibration errors of Nixon et al. (2019).
- CACE bounds the gap between the expected test error and the expected disagreement rate of the algorithm's runs ([[jiang2022assessing]], Theorem 4.2), and in the source's measurements it tracks that gap across the four sources of stochasticity (its Table 1); the bound itself is loose there, and measuring CACE needs labels on $\mathcal{D}$.
- In an experiment the integral is replaced by a sum over bins of confidence values: the source splits $[0, 1]$ into $10$ equally sized bins for each label, so that there are $10 \times K$ bins, merges the bins of the same index over the labels into $N_{\mathcal{B}}$ bins, and weights each merged bin by its mass (its Appendix C.2.1).