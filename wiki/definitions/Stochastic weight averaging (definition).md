---
type: definition
kind: procedure
aliases: [SWA (definition), Stochastic weight averaging]
summary: An average of the parameter vectors that stochastic gradient descent visits along its trajectory with a cyclical or constant learning rate, used as a single model.
source: "[[izmailov2018averaging]]"
locator: "Section 3.2 and Algorithm 1"
axis: algorithm
review: draft
---

**Stochastic weight averaging** (SWA) starts from a parameter vector $\hat\theta$, gained by conventional training, and continues training with [[Stochastic gradient descent (definition)|stochastic gradient descent]] under a cyclical or constant learning rate. It collects the parameter vectors $\theta_i$ at the minimum of each learning-rate cycle (at each epoch, for a constant rate) and returns their equal-weight average

$$\bar\theta = \frac{1}{n_{\mathrm{models}}} \sum_{i=1}^{n_{\mathrm{models}}} \theta_i ,$$

which is used as a single model. When the network has batch normalization, the statistics of the average are recomputed in one further pass over the data before the model is evaluated.

```quote
Following Garipov et al. (2018), we start with a pretrained model $\hat{w}$. [...] Starting from $\hat{w}$ we continue training, using a cyclical or constant learning rate schedule. When using a cyclical learning rate we capture the models $w_{i}$ that correspond to the minimum values of the learning rate (see Figure 2), following Garipov et al. (2018). For constant learning rates we capture models at each epoch. Next, we average the weights of all the captured networks $w_{i}$ to get our final model $w_{\text{SWA}}$.
```

> [!notation]
> - $\hat\theta$ — the parameter vector that the average starts from, gained by conventional training.
> - $n_{\mathrm{models}}$ — the number of parameter vectors along the trajectory that the average collects.
> - $\bar\theta$ — the parameter vector of the averaged model.

## Remarks

- The source writes the parameters as `w`, the starting point as `\hat{w}` and the average as `w_{\text{SWA}}`; here they are $\theta$, $\hat\theta$ and $\bar\theta$.
- The procedure is stochastic only in the sense that the collected vectors are the stochastic iterates of gradient descent; the average itself is deterministic given the trajectory.
- An exponentially decaying running average of the iterates under a decaying learning rate is a different procedure: the source reports that it performs comparably to conventional training rather than better (Section 4).