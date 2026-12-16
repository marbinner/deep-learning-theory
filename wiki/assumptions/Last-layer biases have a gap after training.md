---
type: assumption
summary: One output-layer bias exceeds every other output-layer bias after training.
axis: trajectory
source: "[[wang2023plateau]]"
locator: "Assumption 1, Section 3"
review: draft
---

Among the entries of the output-layer bias vector $b^{(L)}_T$ after training, one entry is strictly larger than all the others: for some class $j^\star$,

$$b^{(L)}_{T,j^\star} - \max_{j \ne j^\star} b^{(L)}_{T,j} > 0 .$$

```quote
For the biases, we initialize them as zeros and assume after training there exists a gap between the largest bias and the second largest, which also holds empirically (see Figure 8). [...] Choosing $i^{*}\in\arg\max_{i\in[k]}b_{i}^{(T)},$ we have
$b_{i^{*}}^{(T)}-\max_{i\neq i^{*}}b_{i}^{(T)}>0.$
Without loss of generality, we assume that $b^{(T)}_{k}>\max_{i\in[k-1]}b^{(T)}_{i}$.
```

> [!notation]
> - $T$ — the end of training.
> - $j^\star$ — the class whose trained bias is largest; the source writes it `i^{*}`.

## Remarks

- This is Assumption 1 of [[wang2023plateau]], called the bias gap there. The source says the gap is essential for a plateau in the error interpolation: with equal biases the interpolated network predicts the trained labels whenever the weight signal dominates.
- The source writes a set of $k$ classes and indexes them by $i$; this note uses $j$ to avoid the wiki's $i$ for training examples.
