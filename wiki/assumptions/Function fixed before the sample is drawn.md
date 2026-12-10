---
type: assumption
summary: The function whose empirical risk is compared with its risk is fixed before the training sample is drawn, so that it does not depend on the sample.
axis: algorithm
source: "[[vonluxburg2008statistical]]"
locator: "Section 4.1"
review: draft
---

The function $f$ is fixed before the training sample is drawn, so it does not depend on the sample. A function chosen from the training sample, as the function returned by a learning algorithm is, does not meet the condition.

```quote
However, there is an important caveat: the Chernoff bound only holds for a fixed function $f$ which does not depend on the training data. However, the classifier $f_{n}$ of course does depend on the training data (we used the training data to select $f_{n}$).
```

## Remarks

- The condition is what separates a bound on the empirical risk of one function from a bound on the function an algorithm returns. The source states the former as Eq. (8) and then shows that empirical risk minimization can fail because its output depends on the sample.
- This is a condition on the `algorithm` part of the setup: it restricts how the function may be obtained, namely independently of the training sample. A function given in advance meets it, and so does one produced from other data or by no algorithm at all.
