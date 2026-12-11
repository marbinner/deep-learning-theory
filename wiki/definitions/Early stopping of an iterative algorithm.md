---
type: definition
kind: procedure
summary: Running an iterative algorithm for a finite number of steps and keeping the iterate at a stopping time chosen by a rule, in place of the limit.
axis: algorithm
source: "[[raskutti2014earlystop]]"
locator: "Abstract and Section 3.1"
review: draft
---

Let an iterative algorithm start from $\theta_0$ and produce iterates $\theta_1, \theta_2, \dots$ on the training sample. **Early stopping** runs it for a finite number of steps and returns the iterate $\theta_\tau$ at a stopping time $\tau$, which is chosen by a **stopping rule**: a map from the data to a positive integer. In place of the limit of training as the number of steps goes to infinity, the estimate is the iterate at a finite time, so the number of steps is a tuning parameter that is chosen instead of, or beside, an explicit penalty.

The stopping rule may be fixed in advance, may be computed from the training sample (a *data-dependent* rule), or may use held-out data or cross-validation. The rule is part of the algorithm: a result that holds under early stopping says which rule it uses and which step sizes the iteration ran with.

```quote
The strategy of early stopping is a regularization technique based on
choosing a stopping time for an iterative algorithm.
```

> [!notation]
> - $\tau$ — the stopping time: the number of steps after which the iteration is stopped.

## Remarks

- In continuous time the same idea takes the iterate of [[Gradient flow (definition)]] at a finite time $t$, and then $t$ is the tuning parameter; the source of that form of the definition writes that smaller $t$ leads to greater regularization ([[ali2019continuous]], Section 2.2).
- The stopping time is not the time at which training stops by itself: on a separable classification problem, gradient descent on a smooth decreasing loss diverges in norm while its direction converges to the maximum-margin classifier ([[Gradient descent on separable data converges to the maximum-margin direction]]), and on an overparameterized least squares problem it converges to a [[minimum-norm least squares estimator|minimum-norm interpolant]]. Early stopping is a deliberate choice of a finite time.
- The wiki files the condition in the `algorithm` part of the setup, with the optimizer, its learning rate, its batch size and its stopping time. A penalty added to the loss, such as a ridge penalty, belongs to the `objective`; early stopping is not a penalty in the objective even where it acts as one.
