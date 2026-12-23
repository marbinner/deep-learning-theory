---
type: paper
title: "Every ordinary differential equation with a strict Lyapunov function is a gradient system"
authors: ["Tomáš Bárta", "Ralph Chill", "Eva Fašangová"]
year: 2012
venue: "Monatshefte für Mathematik 166, 57–72"
doi: 10.1007/s00605-011-0322-4
summary: "Proves that a differential equation with a function that falls along all its solutions is the gradient flow of this function, if lengths and angles are measured by a suitable rule that depends on the point."
review: draft
---

## What it shows

- **The theorem in the title.** Let $\dot u+F(u)=0$ be a differential equation and $E$ a strict Lyapunov function, which means $\nabla E(u)\cdot F(u)>0$ wherever $F(u)\ne0$. Then there is a Riemannian metric $r$, a rule for lengths and angles at each point, for which $F$ is the gradient of $E$. So the equation is the gradient flow $\dot u=-\nabla_rE(u)$. This holds on the open set where $F\ne0$.
- By the abstract, this leads to a new type of gradient inequality and to a result on the convergence of solutions.

## Limits

- The metric is in general not the usual one, and it is not unique. The theorem does not say that the equation is a gradient flow for ordinary lengths in a space with more variables. This needs in addition an embedding theorem such as that of Nash.
- Near points at rest a metric that is continuous there may not exist. The later preprint named below discusses when it does.
- Read for this note: the abstract on the publisher's page, and the statement of the theorem and its idea in the introduction and Sections 2 and 3 of a later preprint by the first author, "Every evolution equation with a strict Lyapunov function is a gradient system". The text of the paper itself was not opened.

> [!notation]
> - $E$ — the function that falls along the solutions.
> - $F$ — the vector field.
> - $u$ — the state.
> - $r$ — the metric.
