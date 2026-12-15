---
type: assumption
summary: The tasks are learned one after another in a fixed order, each by gradient descent on its own loss until it reaches the least-squares solution.
axis: algorithm
source: "[[li2025optimal]]"
locator: "Section 3.2, Eqs. (5)–(6)"
review: draft
---

The $P$ tasks are learned in sequence one by one, without revisiting earlier tasks, each by gradient descent on its task-specific squared error until it reaches the least-squares solution. After task $\mu$, the weight matrix $M_\mu$ is obtained from $M_{\mu-1}$ by leaving unchanged its fit in the directions orthogonal to the current task's inputs and setting its fit in the directions of the current task's inputs to the least-squares solution for task $\mu$.

```quote
We consider task incremental continual learning where $P$ tasks are learned in sequence one by one.
Let us denote the weight after training on the $(\mu-1)$-th task as $W_{\mu-1}$.
Considering learning of the $\mu$-th task from $W=W_{\mu-1}$ using gradient descent on task-specific loss $\epsilon_{\mu}[W]$, the weight after training follows (see Appendix A.2) [...] where $U_{\mu}$ is defined by singular value decomposition (SVD) of $A_{\mu}$, $A_{\mu}=U_{\mu}\Lambda_{\mu}V_{\mu}^{T}$, and $A^{+}$ is the pseudo-inverse of $A$.
Applying it recursively while assuming that $W$ is initialized as a zero matrix prior to the first task, we have [...] (6)
```

> [!notation]
> - $M_\mu$ — the weight matrix after learning the first $\mu$ tasks; the source writes it `W_\mu`.
> - $P$ — the number of tasks.
> - $\mu$ — the index of a task.
> - $A_\mu$ — the mixing matrix of task $\mu$ that generates its inputs from the latent factor.
> - $U_\mu$ — the left factor of the singular value decomposition of the mixing matrix of task $\mu$.
> - $\Lambda_\mu$ — the diagonal factor of that decomposition.
> - $V_\mu$ — the right factor of that decomposition.

## Remarks

- The source assumes zero initialization separately; this wiki states it as [[Zero initialization]].
- The update is the exact least-squares solution for a task given the previous weights; when the input dimension is much larger than the latent dimension the pseudoinverse is approximated by a scaled transpose (Section 3.2).
