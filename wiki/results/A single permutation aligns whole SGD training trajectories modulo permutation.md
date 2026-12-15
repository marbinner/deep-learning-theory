---
type: result
summary: On VGG-16 with layer normalization and ResNet-20 on CIFAR-10, one permutation found at the end of two independent SGD runs keeps the loss barrier between the two training trajectories low at every time of training.
rigor: empirical
provenance: published
source: "[[sharma2024simultaneous]]"
locator: "Section 5.1, Figure 1"
assumes: ["[[CIFAR-10]]", "[[Stochastic gradient descent (definition)]]", "[[Independent random initializations]]", "[[Permutation alignment of two networks]]"]
architectures: ["[[Convolutional networks]]"]
unreported: [objective, regime]
supports: ["[[Most SGD solutions are linearly mode connected modulo permutation]]"]
shows: ["[[Linear mode connectivity modulo permutation]]"]
quantity: ["[[Loss barrier along a linear path]]"]
about: ["[[Permutation symmetry and model merging]]"]
review: draft
---

Train two copies of the same network independently by [[Stochastic gradient descent (definition)|SGD]] on the same data, from [[Independent random initializations|independent initializations]] and different minibatch orders, and let $A_t$ and $C_t$ be the two networks at training time $t$. Compute one permutation $P_{\mathrm{end}}$ at the end of training, by a [[Permutation alignment of two networks|permutation alignment]] of weight or activation matching. Then the [[Loss barrier along a linear path|loss barrier]] between $A_t$ and $P_{\mathrm{end}}[C_t]$ stays low at every time $t$ of training: on VGG-16 with layer normalization trained on [[CIFAR-10]], it drops from around $70\%$ between two differently initialized converged networks to $3$–$8\%$ at any time in training. The same permutation, computed on one pair of parent runs, also aligns the child networks spawned from the parents at each time, from the onset of linear mode connectivity onward.

```quote
We show that a permutation aligning two networks up to linear connectivity also simultaneously aligns a large number of related networks. [...] Specifically, we show that the permutation aligning two fully trained networks also aligns the corresponding partially trained networks at any point throughout the training process.
```

> [!notation]
> - $A_t$, $C_t$ — the two independently trained networks at training time $t$; the source writes them `A_t` and `B_t`.
> - $P_{\mathrm{end}}$ — the permutation computed once, at the end of training, by weight or activation matching.

## Method

The source trains VGG-16 with layer normalization, and ResNet-20 and MLP variants, on CIFAR-10 (and MNIST, SVHN, CIFAR-100 in the appendices), from two independent initializations and minibatch orders. After training it computes a permutation $P_{\mathrm{end}}$ by weight matching or activation matching, and plots the loss barrier between $A_t$ and $P_{\mathrm{end}}[C_t]$ at each training time $t$ (Figure 1, left), and between child networks $A^1_t$ and $P_{\mathrm{end}}[C^1_t]$ spawned from the parents at time $t$ (Figure 1, right). The barrier is the one the source defines in its Equation 1: the maximum increase in loss on the linear path between the two networks, the loss at the intermediate point minus the linear interpolation of the endpoint losses. The source measures barriers in both cross entropy and 0–1 classification error, and calls the latter error barriers; Figure 1's caption and Section 5.1's own description of it call what it plots the loss barrier.

## Remarks

- The source writes the two networks as `A_t` and `B_t`, the permutation as `P_{\mathrm{end}}`, the child networks as `A^1_t`, `A^2_t`, `B^1_t`, and the barrier as the loss barrier; this note writes $A_t$, $C_t$, $P_{\mathrm{end}}$ and the [[Loss barrier along a linear path|loss barrier]], because `B` alone is the batch size in the wiki. The source's one sentence that calls the drop of Figure 1 (left) an "error barrier" conflicts with its own Figure 1 caption and its Equation 1, which define the plotted quantity as the loss barrier.
- This is evidence for [[Most SGD solutions are linearly mode connected modulo permutation]] beyond the endpoints: the conjecture is about the barrier between two SGD solutions, and this measures that the barrier stays low along the whole training trajectory, not only at the end. It is empirical, on the architectures and datasets the source studies, and it does not prove that the permutation exists.
- The source reads its own finding as supporting weak linear connectivity modulo permutation (a permutation for each pair). It also notes that the formal conjecture of [[entezari2022role]] is often misquoted as that weak reading, when in fact it makes the strictly stronger claim that one permutation of each network removes the barrier between it and any other network in the class; the source proves that this property, which it names the Entezari property, implies strong LC mod P when the set of solutions is closed under permutation, but not the converse (Appendix 0.B, Proposition 1).
- The source does not interpret a failure to find a permutation as evidence against linear connectivity, since the existence of a permutation does not depend on the method that finds it.