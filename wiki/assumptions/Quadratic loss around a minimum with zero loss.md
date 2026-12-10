---
type: assumption
summary: Near the endpoint of training the loss is a quadratic bowl whose minimum is at zero loss, so that training follows an Ornstein–Uhlenbeck process.
axis: objective
source: "[[jastrzebski2018three]]"
locator: "Section 2.2, Assumption 1"
review: draft
---

In the final phase of training, the loss surface near the endpoint is approximated by a quadratic bowl with its minimum at zero loss, so that the parameters follow an Ornstein–Uhlenbeck process. The zero minimum reflects the ability of a network to fit its training data exactly.

```quote
As we expect the training to have arrived in a local minima, the loss surface can be approximated by a quadratic bowl, with minimum at zero loss (reflecting the ability of networks to fully fit the training data). Given this the training can be approximated by an Ornstein-Unhlenbeck process. This is a similar assumption to previous papers Mandt et al. (2017); Poggio & et al. (2018).
```

## Remarks

- The assumption is about the shape of the loss as a function of the parameters, not about the data or the network: any twice differentiable objective with a minimum at zero loss meets it near that minimum.
- The paper makes it together with the equality of the gradient covariance and the Hessian ([[Gradient covariance equal to the Hessian]]); the two are separate conditions on separate parts of the setup.
