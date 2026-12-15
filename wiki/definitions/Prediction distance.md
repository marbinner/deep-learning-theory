---
type: definition
kind: quantity
summary: The average over a test set of the squared distance between the predictions of two models.
source: "[[yu2025impossibility]]"
locator: "Definition 2.1"
review: draft
---

For two models $\theta$ and $\theta'$ and a test set of $m$ inputs $x_1, \dots, x_m$, the **prediction distance** is

$$\mathrm{distance}(\theta, \theta') := \frac{1}{m} \sum_{i=1}^{m} \lVert f(x_i; \theta) - f(x_i; \theta') \rVert^2,$$

where $f(x; \theta)$ is the prediction of the model with parameters $\theta$ on the input $x$.

> [!notation]
> - $\mathrm{distance}(\theta, \theta')$ — the prediction distance of two models on the test set, as displayed above. The source writes this quantity with the letter `d`.

```quote
Let $\mathrm{Pred}(\theta,x)\in\mathbb{R}^{h}$ denote the predictions of model $\theta$ on a test point drawn from $X_{\operatorname{test}}=\{x_{i}\}_{i=1}^{m}$. For a pair of models $(\theta_{u},\theta_{r})$, define RE distance as the average distance between the predictions of the two models measured on $X_{\operatorname{test}}$, i.e.,

$d(\theta_{u},\theta_{r})\;:=\;{{1\over m}}\sum_{i=1}^{m}\|\,\mathrm{Pred}(\theta_{u},x_{i})-\mathrm{Pred}(\theta_{r},x_{i})\,\bigr\|_{2}^{2}$
```

## Remarks

- The source calls this the RE distance and defines it for a pair made of an unlearned model and a model retrained on the retain set; [[Retrain equivalence]] is the statement that this distance is at most a tolerance. Here it is the distance between any two models, used by [[Local unlearning on two training orders amplifies their difference exponentially]] to measure how far apart two training orders drift under unlearning.
- The source writes the RE distance with the letter `d`, which this wiki reserves for the input dimension; this note writes it $\mathrm{distance}(\theta, \theta')$ instead, and says in this remark where it stands. The source's predictions are vectors of dimension `h`; this wiki writes them $f(x; \theta)$.
