---
type: assumption
summary: "At the start the two weight matrices of a linear network have the singular vectors of the data, up to a common rotation of the hidden layer, and the same strength on every mode."
axis: initialization
source: "[[chen2023stochastic]]"
locator: "Appendix I.2, assumptions A3 and A4"
uses: ["[[Input-output correlation matrix]]", "[[Deep linear network (definition)]]"]
models: ["[[Deep linear network]]"]
review: draft
---

Let $u_\alpha$ and $v_\alpha$ be the singular vectors of the [[Input-output correlation matrix|input-output correlation matrix]] of the data, and let $e_\alpha$ be orthonormal vectors in the hidden layer. The two weight matrices start as

$$W^{(1)}=\sum_\alpha \omega_\alpha\,e_\alpha v_{\alpha}^{\top},\qquad W^{(2)}=\sum_\alpha \omega_\alpha\,u_\alpha e_{\alpha}^{\top},$$

with one number $\omega_\alpha>0$ for each mode $\alpha$. The student map $W^{(2)}W^{(1)}$ then has the strength $\hat s_\alpha(0)=\omega_{\alpha}^{2}$ on mode $\alpha$.

```quote
We assume that the student network is initialized such that $W_{1}^{(0)}=OA^{(0)}\tilde{V}^{\intercal}$ and $W_{2}^{(0)}=\tilde{U}B^{(0)}O^{\intercal}$ where $A^{(0)}$ and $B^{(0)}$ are diagonal matrices such that $\hat{S}(0)=B^{(0)}A^{(0)}$ and $O\in\mathbb{R}^{d\times d}$ is a random orthonormal matrix such that $O^{\intercal}O=I_{d}$. [...] We assume a balanced initialization such that $W_{1}^{(0)}{W_{1}^{(0)}}^{\intercal}={W_{2}^{(0)}}^{\intercal}W_{2}^{(0)}$.
```

> [!notation]
> - $\alpha$ — the index of a mode of the data.
> - $u_\alpha$, $v_\alpha$ — the output and the input singular vector of mode $\alpha$.
> - $e_\alpha$ — the direction in the hidden layer that carries mode $\alpha$.
> - $\omega_\alpha$ — the weight of mode $\alpha$ in each of the two layers at the start.
> - $\hat s_\alpha(0)$ — the strength of mode $\alpha$ in the product of the two layers at the start.

## Remarks

- The start knows the singular vectors of the data, which a random start does not.
- In the model with [[Label noise aligned with the data modes of a two-layer linear network|label noise aligned with the modes]], the difference of the squared weights of the two layers on a mode decays exponentially, at a rate equal to the learning rate times the variance of the label noise (Lemma I.1 of the source). So the balance between the layers appears on its own. The alignment with the data modes does not.
- [[Training-aligned initialization]] is a stronger condition on the product of the matrices, with the same strength on every mode. [[Balanced weights and aligned modes along training]] asks for the same structure at all times.
