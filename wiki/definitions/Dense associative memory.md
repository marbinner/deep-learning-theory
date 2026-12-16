---
type: definition
kind: object
summary: An associative memory that is a variant of the Hopfield network with a rectified polynomial as its activation function and a storage capacity that increases with the polynomial degree.
axis: architecture
models: ["[[Hopfield network]]"]
source: "[[bielmeier2025effects]]"
locator: "Section 2, Related Work and Background"
review: draft
---

A **Dense Associative Memory (DAM)** is an associative memory that is a variant of the Hopfield network and has a rectified polynomial of a chosen degree as its activation function; its storage capacity increases with that degree.

```quote
Dense Associative Memory (DAM) is a variant of it that has a rectified polynomial of degree $n$ as its activation function, and large storage capacity that increases with $n$ (Krotov & Hopfield, 2016).
```

## Remarks

- The source cites Krotov & Hopfield (2016) for the model and uses a polynomial degree in the range from $6$ to $38$ in its experiments ([[bielmeier2025effects]], Section 3, Model Setup).
- The implementation of [[bielmeier2025effects]] stores the input patterns in memory instead of training weights (Section 3, Model Setup).
