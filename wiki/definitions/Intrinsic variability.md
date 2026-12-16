---
type: definition
kind: quantity
summary: "For a function on the real line, the total variation plus the absolute values of its limits at plus and minus infinity."
source: "[[huster2018limitations]]"
locator: "Definition 4"
review: draft
---

The **intrinsic variability** of a function $f:\mathbb{R}\to\mathbb{R}$ is

$$\mathrm{IV}(f) := V(f) + \lvert f(+\infty)\rvert + \lvert f(-\infty)\rvert,$$

where $V(f)$ is the total variation of $f$ over the whole real line — the supremum of $\sum_{i=1}^{r} \lvert f(\tau_i) - f(\tau_{i-1})\rvert$ over finite increasing sequences $\tau_0 < \dots < \tau_r$ of real numbers — and $f(+\infty)$ and $f(-\infty)$ are the limits of $f$ at the two ends. The source notes that the total variation is finite for neural-network gradients, since their derivative changes only when a ReLU switches state (Section 4.2).

```quote
For a function $f:\mathbb{R}\rightarrow\mathbb{R}$, define a quantity $$I(f)\triangleq V_{-\infty}^{\infty}(f)+\lvert f(\infty)\rvert+\lvert f(-\infty)\rvert$$ (10) and call it the intrinsic variability of $f$.
```

> [!notation]
> - $\mathrm{IV}(f)$ — intrinsic variability of $f$; the source writes it with the letter I, which the wiki reserves for the identity matrix.
> - $V(f)$ — total variation of $f$ over the real line; the source writes `V_{-\infty}^{\infty}`.
> - $\tau$ — a point of a finite increasing sequence of real numbers used to define the total variation.
> - $r$ — number of intervals in the finite sequence defining the total variation.

## Remarks

- The source defines the total variation on a finite interval first (Definition 3) and then writes the total variation over the whole real line in the intrinsic variability; this note writes the total variation over the whole real line as $V(f)$.
- The source applies the quantity to the derivative of a ReLU network, which changes value only when a ReLU switches state, a finite number of times (Section 4.2).
- For the slope of the absolute value function the intrinsic variability is $4$: the total variation is $2$ and the two limits have absolute value $1$ each (Section 4.2).
