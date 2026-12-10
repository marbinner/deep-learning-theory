---
type: assumption
summary: Every dimension of a tensor program tends to infinity, not only the dimension of the vectors a statement is about, and the dimensions of different classes need not grow in a fixed ratio.
axis: regime
source: "[[yang2019tensor]]"
locator: "Theorem F.4"
review: draft
---

Every dimension in the program tends to infinity. A statement about the G-vars of one common dimension class is therefore a statement about a limit in which the other classes grow as well, and the dimensions of different classes need not have a convergent, finite and nonzero ratio.

```quote
as all dimensions in the program tend to infinity (not just the dimension of $\mathcal{C}$) [...] Note that we do not require the dimensions of different CDCs to have a convergent, finite but nonzero, ratio,
```

## Remarks

- The source states the theorem first for the case in which all dimensions are equal, and then removes that restriction in Appendix F.
- This is a stronger requirement than [[Wide hidden layers]]: there the input dimension and the number of samples stay fixed, while here every dimension of the program, including that of the input embedding, grows.
