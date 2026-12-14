---
type: result
summary: When the in-distribution data lie on a low-dimensional subspace and the pretrained features approach the true ones, the ratio of the out-of-distribution risks of linear probing and fine-tuning converges to zero.
rigor: proved
kind: theorem
provenance: published
source: "[[kumar2022fine]]"
locator: "Theorem A.8"
assumes: ["[[Linear feature extractor with a linear head (definition)]]", "[[Fine-tuning (definition)]]", "[[Linear probing (definition)]]", "[[Gradient flow (definition)]]", "[[Squared loss]]", "[[Noiseless linear target]]", "[[Training span narrower than the input dimension]]", "[[In-distribution data on a low-dimensional subspace]]", "[[Out-of-distribution data outside the training span]]", "[[Pretrained feature extractor close to the true one]]", "[[Random or zero initialization of the head]]", "[[Non-degenerate overlap of the true feature space with the data]]"]
quantity: ["[[Out-of-distribution risk]]"]
models: ["[[Linear regression]]"]
about: ["[[Fine-tuning theory]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Take the setting of [[Out-of-distribution error of fine-tuning is bounded below by feature distortion]]: the [[Linear feature extractor with a linear head (definition)|linear feature extractor and head]], [[Fine-tuning (definition)|fine-tuning]] and [[Linear probing (definition)|linear probing]] under [[Gradient flow (definition)|gradient flow]] on the [[Squared loss|squared loss]], a [[Noiseless linear target|noiseless linear target]], [[Training span narrower than the input dimension]] with $\rho < d - \kappa$, [[In-distribution data on a low-dimensional subspace]] with $\kappa < \rho < d - \kappa$, [[Out-of-distribution data outside the training span]], and a [[Random or zero initialization of the head|random or zero head]]. Suppose the true feature space and the data satisfy [[Non-degenerate overlap of the true feature space with the data]].

Then along any sequence of pretrained extractors $\Phi_0^{(i)}$ whose [[Feature extractor distance|distance]] to $\Phi^\star$ tends to zero, the ratio of the out-of-distribution risks of the linear-probing solution and of the fine-tuning trajectory satisfies

$$\frac{R_{\mathrm{ood}}\bigl(v_{\mathrm{lp}}^\infty, \Phi_0^{(i)}\bigr)}{\inf_{t \ge 0} R_{\mathrm{ood}}\bigl(v_{\mathrm{ft}}^{(i)}(t), \Phi_{\mathrm{ft}}^{(i)}(t)\bigr)} \xrightarrow{\ \mathbb{P}\ } 0 \qquad \text{as } i \to \infty,$$

where the convergence is in probability over the draw of the training data and of the initial head.

```quote
In the linear overparameterized setting, under the ID subspace assumption, fix the dimensions of the setting $d,k,m$, number of examples $n$, the ID subspace $S$, ID distribution $P_{\mathsf{id}}$, the distribution over the head $v_{0}$, and the ground truth parameters $v_{\star},B_{\star}$. Assume the non-degeneracy conditions $\cos\theta_{\mathsf{max}}(R_{*},S)>0$ and $\cos\theta_{\mathsf{max}}(R_{*},S^{\perp})>0$ where $R_{*}=\mbox{rowspace}(B_{\star})$. Given a sequence of pretrained feature extractors $\{B_{0}^{i}\}_{i=1}^{\infty}$ with $B_{0}^{i}\to B_{\star}$, where the limit is in the pseudometric given by Definition 3.1, the ratio of OOD errors of linear probing and fine-tuning converges in probability to $0$:

$$\frac{L_{\mathsf{ood}}({v_{\mathsf{lp}}^{\infty}}^{i},B_{0}^{i})}{\inf_{t\geq 0}L_{\mathsf{ood}}({v_{\mathsf{ft}}}^{i}(t),{B_{\mathsf{ft}}}^{i}(t))}\overset{p}{\to}0,\text{as } i\to\infty.$$
```

> [!notation]
> - $v_{\mathrm{lp}}^\infty$ — the head that linear probing converges to.
> - $v_{\mathrm{ft}}$, $\Phi_{\mathrm{ft}}$ — the head and the feature extractor of fine-tuning.

## Proof

In the source, Appendix A.3. The lower bound on the fine-tuning error there is positive for large $i$, while the linear-probing error is bounded by a constant times the square of the feature extractor distance, which tends to zero.

## Remarks

- The source states the result informally as Theorem 3.5 and proves the form above as Theorem A.8. The ratio has the linear-probing error in the numerator, so the theorem says that linear probing has the smaller out-of-distribution error of the two.
- The source's experiments report that the conclusion reverses when the pretrained features are not good, as with the MoCo-v1 checkpoint that is 10% worse on ImageNet, or when the shift is small, as with CIFAR-10.1 (Section 4.3). Those are experiments, not instances of this theorem.