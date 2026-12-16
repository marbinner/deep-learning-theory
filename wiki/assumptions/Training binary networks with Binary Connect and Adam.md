---
type: assumption
summary: Binary networks are trained by Binary Connect with Adam at learning rate ten to the minus four.
axis: algorithm
source: "[[pakman2026revisiting]]"
locator: "Table 2"
review: draft
implies: ["[[Adam]]"]
---

Gradient descent or stochastic gradient descent trains the binary-weight network with the Binary Connect algorithm and the [[Adam]] optimizer at learning rate $10^{-4}$. Stochastic gradient descent uses mini-batches of size 5, 30 and 60 for training sets of size 30, 300 and 600 respectively.

```quote
GD and SGD training were performed using the Binary Connect algorithm (Courbariaux et al., 2015) with the Adam optimizer (learning rate $10^{-4}$). SGD was performed with mini-batches of size $5,30,60$ for datasets of sizes $D=30,300,600$ respectively, balanced over ten classification categories.
```

## Remarks

- The source reports the training procedure in the caption of Table 2 and does not name the loss used to train the networks (Section 4 and Table 2).
- The networks of the experiments achieve zero training error (Figure 3 caption).
