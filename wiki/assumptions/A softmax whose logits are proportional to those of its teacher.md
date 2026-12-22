---
type: assumption
summary: "On every input, the logits of the trained softmax point in the direction of the logits of a fixed teacher softmax, so that only one positive scale is left to learn, and the scale of the teacher is much larger."
axis: [trajectory, target]
source: "[[liu2026emergent]]"
locator: "Appendix B.4, Definition 1 and Assumption 1"
review: draft
---

A softmax module of a network has the logits $v(x) \in \mathbb{R}^q$ on the input $x$, with entries that sum to zero. It is trained to approach a fixed teacher softmax with the logits $v^\star(x)$. The module is **aligned** if

$$\frac{v(x)}{\beta} = \frac{v^\star(x)}{\beta^\star} \quad \text{for every input } x,$$

where $\beta$ and $\beta^\star$ are the standard deviations of the two sets of logits. The source calls $\beta$ the coldness. The teacher is much colder than the student: $\beta^\star \gg \beta$.

```quote
We next introduce the assumptions facilitating further analysis. As in the main text, we define coldness $\beta$ as the standard deviation of $y$ and $\beta^{*}$ as the standard deviation of $y^{*}$. The student is often aligned in early training: [...] Under the setup (Definition 1), the student has $y\propto y^{*}$ for all inputs, such that the loss only depends on $\beta$ and $\beta^{*}$.
```

> [!notation]
> - $v(x)$ — the logits of the softmax on the input $x$; $v^\star(x)$ are those of its teacher.
> - $q$ — the number of logits.
> - $\beta$ — the coldness of a softmax: the standard deviation of its logits. $\beta^\star$ is that of the teacher.

## Remarks

- The softmax can be the last layer of a classifier or a language model, or one in the middle, such as the weights of an attention head. In the second case the teacher is the setting that the head has to reach.
- A large coldness means a softmax that puts almost all its weight on one entry.
