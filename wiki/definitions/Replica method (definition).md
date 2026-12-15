---
type: definition
kind: procedure
summary: "The procedure that computes the typical value of a disordered partition function from its average over an integer number of copies, continued to zero copies."
source: "[[malatesta2023high]]"
locator: "Section 2.4"
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

The **replica method** computes the quenched average of the free entropy of a system whose partition function $Z$ depends on random disorder, by the identity

$$\langle \log Z \rangle = \lim_{r \to 0} \frac{\langle Z^{r} \rangle - 1}{r} = \lim_{r \to 0} \frac{1}{r} \log \langle Z^{r} \rangle ,$$

where $\langle \cdot \rangle$ is the average over the disorder and $Z$ is the partition function at fixed disorder. For an integer $r$, $Z^{r}$ is the partition function of $r$ independent copies — replicas — of the system with the same disorder, and its average over the disorder is a computation over $r$ coupled copies. The method averages $Z^{r}$ for integer $r$, then continues the result analytically to $r \to 0$.

```quote
In order to compute the average of the log we use the replica trick [...] The replica method consists in performing the average over the disorder of $Z^{n}_{\mathcal{D}}$ considering $n$ integer (a much easier task with respect to averaging the log of $Z_{\mathcal{D}}$), and then performing an analytic continuation of the result to $n\to 0$ [8].
```

> [!notation]
> - $Z$ — the partition function of the system at fixed disorder.
> - $r$ — the number of replicas, the power to which the partition function is raised. The source writes it `n`; this note writes $r$ because $n$ is the number of training examples in this wiki.

## Remarks

- The average of $\log Z$ is the **quenched** average. It is not the logarithm of the average, $\log \langle Z \rangle$, which is the **annealed** average and is only an upper bound on the quenched free entropy (source, Section 2.3).
- The continuation to $r \to 0$ is the non-rigorous step: the average is computed for integer $r$, where the copies exist, and the result is assumed to extend to real $r$ near zero.
- The method was first used on spin glasses and then applied to neural networks by Gardner ([[malatesta2023high]], Section 2.4).