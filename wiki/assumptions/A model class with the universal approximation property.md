---
type: assumption
summary: The union of the model classes over their hyper-parameters can approximate every continuous function on the input space to any accuracy.
axis: architecture
source: "[[ayed2023data]]"
locator: "Definition 6"
uses: ["[[Universal approximation property]]"]
review: draft
---

The model class is rich enough to have the [[Universal approximation property]]: for every continuous target on the compact input space and every accuracy, some model in the union of the classes indexed by their hyper-parameters approximates it to within that accuracy.

```quote
A family of continuous functions $\Psi$ has the universal approximation property if for any continuous function $f:\mathcal{X}\rightarrow\mathcal{Y}$ and $\epsilon>0$, there exists $\psi\in\Psi$ such that

$$\textup{max}_{x\in\mathcal{X}}|f(x)-\psi(x)|\leq\epsilon$$
```

## Remarks

- The property is about the set of functions that the class can represent, not about the functions that training finds. The theorem that uses it is about what no pruning algorithm can do when the class is this rich.
- Feed-forward networks with a continuous non-polynomial activation have it; [[ayed2023data]] uses this to obtain corollaries for wide, deep and convolutional networks (Corollaries 3, 4 and 5).
