---
type: definition
aliases: [Index, Number of negative-curvature directions]
kind: quantity
summary: The number of eigenvalues of the Hessian at a critical point that are negative, counting the directions in which the objective falls.
source: "[[dauphin2014identifying]]"
locator: "Section 2"
review: draft
---

Let $\theta^\star$ be a [[Critical point|critical point]] of the training objective $\mathcal{L}$ on a $p$-dimensional parameter space, and $H(\theta^\star)$ its Hessian. The **index** of $\theta^\star$ is the number of eigenvalues of $H(\theta^\star)$ that are negative, and the **index fraction** is that number divided by $p$, the fraction of directions in which the objective falls at $\theta^\star$; the source calls that fraction the index. For a non-degenerate critical point (all eigenvalues nonzero), index $0$ is a local minimum, index $p$ is a local maximum, and an index strictly between $0$ and $p$ is a saddle; a degenerate critical point can have index $0$ and still be a saddle, as $\theta^3$ at $0$.

```quote
One particular result by Bray and Dean (2007) derives how critical points are distributed in the $\epsilon$ vs $\alpha$ plane, where $\alpha$ is the index, or the fraction of negative eigenvalues of the Hessian at the critical point, and $\epsilon$ is the error attained at the critical point.
```

> [!notation]
> - $\varepsilon$ — the value of the training objective at a critical point, in the plane in which the critical points are counted; not the accuracy of an estimate and not the tolerance of a convergence result.

## Remarks

- The source counts the index as a fraction and writes it `$\alpha$`, and writes the value of the objective at the critical point `$\epsilon$`; the wiki keeps `$\alpha$` for the margin of a [[Strict saddle]] and the value of the objective for `$\mathcal{L}(\theta^\star)$`, so this definition names both quantities and gives neither a letter.
- [[dauphin2014identifying]] reports from the result of Bray and Dean (2007) that it reviews that the two quantities of that plane, the index fraction and the error, are strongly correlated: the larger the error the larger the index fraction, so that a critical point of high error is likely to be a saddle and not a local minimum. The correlation is the consequence the paper draws from that one result; the other work it reviews, Fyodorov and Williams (2007), is placed a paragraph later on the exponential rarity of high-error local minima, not on the correlation.
- The index and [[Sharpness|the sharpness]] are different quantities: the sharpness is the largest eigenvalue of the Hessian and says how large a step to take, the index how many of the eigenvalues are negative and says which of the types of non-degenerate [[Critical point]] the point is.