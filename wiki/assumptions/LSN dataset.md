---
type: assumption
summary: "The LSN dataset has a linear coordinate and a 3-slab coordinate that both perfectly predict the binary label, and all other coordinates are Gaussian noise."
axis: [data, target]
source: "[[shah2020pitfalls]]"
locator: "Section 3.1"
review: draft
---

In the linear-slab-noise (LSN) dataset, the label $y$ is uniform on $\{-1,1\}$; given $y$, the first coordinate is $x_1=y$ (the linear coordinate), the second is $x_2 = \frac{y+1}{2}\varepsilon$ with $\varepsilon$ an independent uniform sign (the 3-slab coordinate), and the remaining $d-2$ coordinates are independent standard Gaussian noise. Both the linear coordinate and the 3-slab coordinate alone determine $y$ exactly.

```quote
In LSN, conditioned on the label $y$, the first and second coordinates of $x$ are singleton linear and $3$-slab blocks: linear and $3$-slab blocks have support on $\{\scalebox{0.75}[1.0]{$-$}1,1\}$ and $\{\scalebox{0.75}[1.0]{$-$}1,0,1\}$ respectively. The remaining coordinates are standard gaussians and not predictive of the label.
```

> [!notation]
> - $\varepsilon$ — an independent Rademacher sign sampled uniformly from $\{-1,1\}$.

## Remarks

The source calls this dataset a stylized version of LMS-$k$ that is amenable to theoretical analysis; both the linear and the 3-slab coordinate are fully predictive, so a classifier relying on either alone attains zero error. The condition fixes the data and how the label arises jointly, and leaves the network, loss and optimizer to the statement that uses it.
