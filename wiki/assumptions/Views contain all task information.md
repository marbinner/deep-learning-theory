---
type: assumption
summary: Each of two views contains as much mutual information about the downstream label as the input does.
axis: target
source: "[[tian2020what]]"
locator: "Proposition 3.1"
review: draft
---

For a downstream task with label $y$ and input $x$, two views $v_1,v_2$ of $x$ **contain all task information** when each view carries all the information about $y$ that $x$ carries:

$$\mathrm{I}(v_1;y)=\mathrm{I}(v_2;y)=\mathrm{I}(x;y).$$

```quote
Given a downstream task $\mathcal{T}$ with label $\mathbf{y}$, the optimal views created from the data $\mathbf{x}$ are $(\mathbf{v_{1}}^{*},\mathbf{v_{2}}^{*})=\argmin_{\mathbf{v_{1}},\mathbf{v_{2}}}I(\mathbf{v_{1}};\mathbf{v_{2}})$, subject to $I(\mathbf{v_{1}};\mathbf{y})=I(\mathbf{v_{2}};\mathbf{y})=I(\mathbf{x};\mathbf{y})$.
```

> [!notation]
> - $v$ — a view of the input; $v_1$ and $v_2$ are the two views.
> - $\mathrm{I}$ — the mutual information between two random variables, in nats ([[Mutual information]]).

## Remarks

- The constraint is the opposite end of the missing-information regime in Section 3.2 of [[tian2020what]]: there, the mutual information between the two views is less than the task information in the input, so some task-relevant information is not shared by the views and downstream performance degrades.
- In [[InfoMin views preserve task information while minimizing mutual information]], this constraint restricts the views over which mutual information is minimized; the source notes that without a fully-labeled training set specifying the downstream task, evaluating how much task-relevant information the views contain at training time is challenging (Section 3.2 of [[tian2020what]]).
