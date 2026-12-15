---
type: result
summary: In the infinite-data limit, a linear hypernetwork student whose modules are an invertible linear transformation of the teacher's composes every module combination, when the training support is compositional and connected.
rigor: proved
kind: theorem
provenance: published
source: "[[schug2024discovering]]"
locator: "Theorem 1"
assumes: ["[[Modular task set with held-out combinations]]"]
independent-of: [initialization]
shows: ["[[Compositional generalization (definition)]]"]
uses: []
models: []
architectures: []
review: draft
---

Consider the multi-task teacher–student setting of [[schug2024discovering]]: a teacher–student pair of linear hypernetworks, the student's dimensions matching the teacher's, in which the teacher generates each task's network parameters as a sparse combination of modules and the student, which never sees the task code, is trained to fit the teacher on the training tasks. If the training distribution has compositional support — every module occurs in some training task — and connected support — no subset of modules appears only in isolation from the rest — the input distribution has full support, the task-code distribution satisfies an additional smoothness condition and the teacher's parameters are non-degenerate, then in the infinite-data limit a student that fits the teacher on every training task fits it on every task of every module combination: its modules are an invertible linear transformation of the teacher's, up to permutation and sign. A finite number of tasks per task family, linear in the number of modules, suffices almost surely. The assumptions of compositional support, connected support and a matching hidden dimension are also necessary for the implication, all other things being equal: Appendix A.3 constructs failure cases in which one of them is violated.

```quote
Assuming that $\mathcal{P}_{\bm{z}}$ has compositional and connected support, $\mathcal{P}_{\bm{x}}$ has full support in the input space and the student dimensions match that of the teacher, i.e. $\hat{M}=M\leq n,\hat{h}=h$, then under an additional smoothness condition on $\mathcal{P}_{\bm{z}}$ and non-degeneracy of $(\Theta,{\bm{a}})$, we have that [...] i.e. if the student optimizes $(\hat{\Theta},\hat{{\bm{a}}})$ to fit the teacher on $\mathcal{P}_{\bm{z}}$, it achieves compositional generalization. Furthermore, if the student achieves zero loss on a finite number, $N=\dim(\spn(Z_{k}))+1$, of i.i.d. samples of tasks for each $Z_{k}$ from $\mathcal{P}_{\bm{z}}$ it will generalize compositionally almost surely.
```

> [!notation]
> - $\mathcal{P}_{\bm{z}}$ — the distribution over the task codes of the training tasks.
> - $\hat{{\bm{z}}}$ — the task code the student infers for a task; the source writes it with a hat over a bold `z`.
> - $\bm{x}$ — an input of a task: a point of the input space.
> - $Z_k$ — the $k$-th task family: the set of task codes of the tasks that share one binary mask; the source writes it `Z_k`.
> - $M$ — the number of teacher modules.
> - $h$ — the teacher's hidden dimension.
> - $N$ — the number of i.i.d. tasks of a task family on which the student achieves zero loss; the source writes it `N`.

## Proof

The source proves the theorem in Appendix A.4, for ReLU and for a class of smooth activation functions, building on the characterization of the global minima of MLP losses in the infinite-data limit; the informal statement above is Theorem 1 of Section 3.2, and the equivalence with linear identification is Theorem 2 of the same section. The theorem states what a perfect student achieves; it says nothing about whether learning reaches one — the remark below records the source's own caution on that point.

## Remarks

- The theorem is stated in the infinite-data limit for a teacher–student pair of linear hypernetworks with matched dimensions and non-degenerate parameters, and the theorem's own statement is silent about how a student reaches the zero-loss solution: the source says it cannot guarantee that gradient-based learning reaches the modular solution even when it is the global optimum, and that the situation outside the teacher–student setting, in particular the effect of overparameterization, is less clear.
- The result is the theoretical counterpart of the empirical finding of [[A hypernetwork meta-learned on modular tasks composes held-out combinations exactly under connected support]], which tests the same conditions with finite data and meta-learning.