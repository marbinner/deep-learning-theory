---
type: assumption
summary: The target embedding is differentiated like the predicted one, so the gradient of the prediction loss is taken through both branches.
axis: objective
source: "[[tian2021dynamics]]"
locator: "Theorem 2"
uses: ["[[Stop-gradient prediction loss]]"]
review: draft
---

In the [[Stop-gradient prediction loss]] the target embedding is held constant by the stop-gradient. **No stop-gradient** is the condition that it is not: the squared distance $\lVert P z_1 - z_2 \rVert^2$ is differentiated through both embeddings, so the target branch $z_2 = W^{(1)} x_2$ also moves with the online weights, and the gradient it contributes is added to the one through the prediction branch.

```quote
With $W_{\mathrm{a}}=W$ (SimSiam case), removing the stop-gradient signal yields a gradient update for $W$ given by positive semi-definite (PSD) matrix $H(t):=X^{\prime}\otimes(W_{p}^{\intercal}W_{p}+I_{n_{2}})+X\otimes\tilde{W}_{p}^{\intercal}\tilde{W}_{p}+\eta I_{n_{1}n_{2}}$ (here $\tilde{W}_{p}:=W_{p}-I_{n_{2}}$ and $\otimes$ is the Kronecker product):
```

> [!notation]
> - $\tilde{P}$ — the predictor centred at the identity, $\tilde{P} = P - I_m$.

## Remarks

- The loss value is the same with and without the stop-gradient; only the gradient differs. This is why the condition is on the `objective` and not on the data or the architecture.
- The source states the case for the target weights equal to the online weights (SimSiam) and calls the result "no-stop gradient will not work" in its Appendix A.
- In the source's equation the matrix adds $\eta I$, its weight decay rate; this wiki writes $\lambda$ for the strength of a penalty.
