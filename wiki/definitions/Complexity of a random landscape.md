---
type: definition
kind: quantity
summary: The exponential rate at which the mean number of critical points of a random function below a level grows with the dimension.
source: "[[auffinger2013random]]"
locator: "Section 1 and Section 2"
review: draft
---

Let $\mathcal{L}_\Lambda$ be a random function on a sphere of dimension $\Lambda$, and let $\mathrm{Crit}_\Lambda(u)$ be the number of its [[Critical point|critical points]] whose value is at most $\Lambda u$, and $\mathrm{Crit}_{\Lambda,k}(u)$ the number of those whose [[Index of a critical point|index]] is $k$. The **complexity** of the random function below the level $u$ is the limit

$$\lim_{\Lambda\to\infty}\frac{1}{\Lambda}\log \mathbb{E}\bigl[\mathrm{Crit}_\Lambda(u)\bigr],$$

and the **complexity of index $k$** is the same limit with $\mathrm{Crit}_{\Lambda,k}(u)$ in place of $\mathrm{Crit}_\Lambda(u)$. The complexity is the exponential rate of the *mean* number of critical points: a positive value says that the mean grows exponentially in the dimension, a negative one that it vanishes exponentially, and a zero that it neither grows nor vanishes at an exponential rate.

```quote
We study here the complexity of these random functions, i.e the exponential behavior of the mean number of critical points, and more importantly of the mean number of critical points of given index in a given level set.
```

> [!notation]
> - $\mathrm{Crit}$ — the number of critical points of the random function whose value is at most $\Lambda u$; $\mathrm{Crit}_\Lambda(u)$ counts all of them and $\mathrm{Crit}_{\Lambda,k}(u)$ those of index $k$.
> - $\Lambda$ — the dimension of the sphere on which the random function is defined.
> - $u$ — the level, as an energy per spin: the critical points counted are those whose value is at most $\Lambda u$.

## Remarks

- The level is written $\Lambda u$ and not $u$ because the value of the Hamiltonian grows with the dimension: the source normalises it this way, so that $u$ is an energy per spin.
- The complexity is a property of the mean and not of a typical landscape. The source says that it cannot pass from one to the other without a control of the second moment, which it does not prove ([[auffinger2013random]], Remark 2.16).
- The word is used in the same sense in the physics literature the source compares itself with, where the count is over the solutions of the Thouless–Anderson–Palmer equations rather than over the critical points ([[auffinger2013random]], Section 6).
