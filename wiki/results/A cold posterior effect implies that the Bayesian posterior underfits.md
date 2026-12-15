---
type: result
summary: If increasing the inverse temperature slightly above one lowers the Bayes loss, the empirical Gibbs loss also falls, so the Bayesian posterior underfits the training data.
rigor: proved
provenance: published
kind: theorem
source: "[[zhang2024if]]"
locator: "Section 3, Theorem 2, Proposition 3 and Insight 1"
uses: ["[[Tempered posterior]]", "[[Posterior density of the parameters]]"]
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
review: draft
---

For any data-generating distribution, model and training sample, define the cold posterior effect by a negative derivative of the Bayes loss of the tempered posterior with respect to the inverse temperature at one. The gradient of the empirical Gibbs loss of the tempered posterior is minus the variance of the log-likelihood under the tempered posterior, so increasing the inverse temperature lowers the empirical Gibbs loss. A necessary condition for the cold posterior effect is that the empirical Gibbs loss of the Bayesian posterior is strictly greater than the minimum negative log-likelihood over parameters. Together with Theorem 2, when the cold posterior effect is present, the test loss and the empirical Gibbs loss both decrease as the inverse temperature rises above one. The Bayesian posterior therefore underfits: another posterior has both lower training and lower test loss.

```quote
#### Theorem 2 .

The gradient of the empirical Gibbs loss of the tempered posterior $p^{\lambda}$ satisfies

$$\forall\lambda\geq 0\quad\nabla_{\lambda}\hat{G}(p^{\lambda},D)=-\mathbb{V}_{p^{\lambda}}\big(\ln p(D|{\boldsymbol{\theta}})\big)\leq 0\,,$$

(5)

where $\mathbb{V}(\cdot)$ denotes the variance.
[...]
#### Proposition 3 .

A necessary condition for the presence of the CPE, as defined in Definition 1, is that

$$\hat{G}(p^{\lambda=1},D)>\min_{\boldsymbol{\theta}}-\ln p(D|{\boldsymbol{\theta}})\,.$$
[...]
#### Insight 1 .

Definition 1 in combination with Theorem 2 state that if the CPE is present, by making $\lambda>1$, the test loss $B(p^{\lambda})$ and the empirical Gibbs loss $\hat{G}(p^{\lambda},D)$ will be reduced at the same time. Furthermore, Proposition 3 states that the Bayesian posterior still has room to fit the training data further (e.g., by placing more probability mass on the maximum likelihood estimator). From here, we can deduce that the presence of CPE implies that the Bayesian posterior ($\lambda=1$) is underfitting, because there exists another posterior (i.e, $\rho^{\lambda}({\boldsymbol{\theta}}|D)$ with $\lambda>1$) that has lower training (Proposition 3) and testing (Definition 1) loss at the same time. In short, if there is CPE, the Bayesian posterior is underfitting. Or, equivalently, if the Bayesian posterior does not underfit, there is no CPE.
```

## Proof

The source proves Theorem 2 in Appendix A.1 by differentiating the empirical Gibbs loss of the tempered posterior with respect to the inverse temperature and identifying the derivative as minus the variance of the log-likelihood. Proposition 3 follows from the lower bound of the empirical Gibbs loss by the minimum negative log-likelihood and the expression for the derivative of the Bayes loss in Proposition 6 (Appendix A.3). The implication for underfitting is the source's Insight 1.

## Remarks

- The corresponding optimality characterization is Theorem 4: the derivative of the Bayes loss is zero at inverse temperature one exactly when updating the posterior with a new sample from the data-generating distribution, averaged over samples, leaves the empirical Gibbs loss on the original training data unchanged.
- The source does not claim that the effect has a single cause; likelihood and prior misspecification both act through underfitting (Sections 4 and 5).
