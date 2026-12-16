---
type: assumption
summary: The feedback-alignment dynamics are the continuous-time limit obtained from batch-averaged updates as the batch size becomes large and the learning rate tends to zero.
axis: regime
source: "[[lillicrap2014random]]"
locator: "Supplementary Information, before Theorem 1"
review: draft
---

The dynamics of feedback alignment are the continuous-time limit of batch-averaged training: the batch size is large enough that the update is the expected change over a training example, and the learning rate $\eta$ tends to zero so that the discrete-time learning dynamics converge to a continuous-time dynamical system. The theorem of the source is proved for this continuous-time dynamical system.

```quote
Instead of modifying the parameters $A$ and $W$ after experiencing a single training pair $(\boldsymbol{x},T\boldsymbol{x})$, it is possible to expose the network to many training examples, and then make a single parameter change proportional to the average of the parameter changes prescribed by each training pair. Learning in this way is referred to as batch-learning.
In the limit as batch size becomes large the change in the parameters becomes deterministic and proportional to the expected change from a data point.
[...]
In the limit as the learning rate, $\eta$ becomes small these discrete time learning dynamics described converge to the continuous time dynamical system
[...]
We will work within the context of this continuous time dynamical system when proving theorem 1.
```

## Remarks

The source obtains the batch-averaged dynamics under the separate condition that the inputs are standard normal; that data condition is recorded as [[Isotropic Gaussian covariates]]. The limit is taken after the batch average, so the assumption is not a claim about stochastic gradient descent at a finite batch size or finite learning rate.
