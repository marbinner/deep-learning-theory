---
type: definition
kind: property
axis: architecture
summary: An encoder of one view that retains all the information the view has about the other view, and among those retains the least information about its own view.
source: "[[tian2020what]]"
locator: "Definitions 1 and 2"
review: draft
---

Let $v_1$ and $v_2$ be two views of an input. An encoder $e_1$ of $v_1$ is **sufficient** if it preserves all the information about $v_2$ that $v_1$ contains,

$$\mathrm{I}(v_1;v_2)=\mathrm{I}(e_1(v_1);v_2),$$

and it is **minimal sufficient** if, among sufficient encoders, it retains the least information about $v_1$:

$$\mathrm{I}(e_1(v_1);v_1)\leq\mathrm{I}(e(v_1);v_1) \quad \text{for every sufficient } e.$$

The definition is symmetric for an encoder of $v_2$.

```quote
The encoder $f_{1}$ of $\mathbf{v_{1}}$ is sufficient in the contrastive learning framework if and only if $I(\mathbf{v_{1}};\mathbf{v_{2}})=I(f_{1}(\mathbf{v_{1}});\mathbf{v_{2}})$.
[...]
A sufficient encoder $f_{1}$ of $\mathbf{v_{1}}$ is minimal if and only if $I(f_{1}(\mathbf{v_{1}});\mathbf{v_{1}})\leq I(f(\mathbf{v_{1}});\mathbf{v_{1}}),\forall\>f$ that is sufficient.
```

> [!notation]
> - $v$ — a view of the input; $v_1$ and $v_2$ are the two views.
> - $e$ — an encoder of a view; $e_1$ is the encoder of $v_1$.
> - $\mathrm{I}$ — the mutual information between two random variables, in nats ([[Mutual information]]).

## Remarks

- The source's Definition 1 states sufficiency for the encoder of $v_1$ and Definition 2 states minimality among sufficient encoders; its Definitions 2 and 3 use these to define the optimal representation of a task for the contrastive setting. The source writes the encoder as `f_1`.
- The definition is used in [[InfoMin views preserve task information while minimizing mutual information]], where the views are chosen among those whose encoders are minimal sufficient.
