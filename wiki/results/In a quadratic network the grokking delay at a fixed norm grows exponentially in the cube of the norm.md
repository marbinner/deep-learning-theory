---
type: result
summary: Held at a fixed norm by gradient flow, a quadratic network that has fitted modular addition generalizes after a time exponential in the cube of the norm under the cross-entropy loss, and not under the squared loss.
rigor: empirical
experiment: pinned-norm-delay
assumes: ["[[Gradient flow on a sphere of fixed parameter norm]]", "[[Modular addition task]]", "[[Homogeneous network]]", "[[No explicit regularization]]"]
uses: ["[[At a fixed norm the time to reach a margin is at least exponential in the logit scale]]", "[[At a fixed norm the path of gradient flow depends on the norm and the temperature through the logit scale alone]]"]
models: ["[[Modular arithmetic tasks]]", "[[Two-layer network]]"]
architectures: ["[[Multilayer perceptron]]"]
shows: ["[[Grokking]]"]
provenance: original
author: "Claude Opus 5.6"
date: "2026-12-22"
about: ["[[Grokking]]"]
review: draft
---

Train a two-layer network without biases and with a quadratic activation, which is homogeneous of order 3 in its parameters, on the [[Modular addition task|addition of residues]] modulo $P=23$ with 70% of the pairs. First fit the training set. Then hold the norm of the parameters at a value $r$ by [[Gradient flow on a sphere of fixed parameter norm|gradient flow on the sphere]], and call the time until the test accuracy is 0.9 the delay $T(r)$. The numbers below are those of the four random splits and starts that the experiment runs. Other seeds spread further, as the remarks say. In each of the four:

- **Under the [[Cross-entropy loss|cross-entropy loss]]** the network that has just fitted the training set has a test accuracy of at most 0.45. The delay at $r=48$ is at least $5\cdot10^8$ times the delay at $r=32$, a norm 1.5 times smaller. The slope of $\log T$ in $r^3$ between the two is between 0.95 and 1.05 times the normalized margin $\bar\gamma$ with which the network arrives at $r=48$, so that $T(r)$ grows roughly like $\mathrm{e}^{\bar\gamma r^3}$. The slope from $r=40$ to $r=48$ is between 0.95 and 1.1 times the slope from $r=32$ to $r=40$.
- **Against the lower bound** of [[At a fixed norm the time to reach a margin is at least exponential in the logit scale]], computed from the training loss at the two ends of the delay, the delay is between $2\cdot10^8$ and $5\cdot10^8$ times as long. From one of the three norms to another this factor changes by at most 1.4 times.
- **A temperature undoes the norm.** With the outputs divided by $(48/32)^3$, the delay at $r=48$ is $(48/32)^2=2.25$ times the delay at $r=32$, within 0.03.
- **Under the [[Squared loss|squared loss]]** the test accuracy after the fit is at most 0.15, and a norm that is 1.5 times as large, $r=18$ in place of $r=12$, makes the delay at most 3 times as long.

> [!notation]
> - $P$ — the modulus: the number of residues.
> - $r$ — the norm at which the parameters are held.
> - $T(r)$ — the delay at the norm $r$: the time of the flow from the fitted network until the test accuracy is 0.9.
> - $\bar\gamma$ — the normalized margin: the smallest margin on the training set divided by $r^3$.

## Method

The network computes $f_k(a,s)=\sum_{j=1}^{64}V_{kj}(A_{aj}+D_{sj})^2$ for the pair of residues $(a,s)$ and has 4416 parameters. The split has 370 training and 159 test pairs. The entries start as independent normal variables, rescaled to the norm 22 for the cross-entropy loss and 12 for the squared loss, at which the flow runs until every training pair is classified correctly. From that one state the parameters are rescaled to each of the held norms and the flow goes on. It is followed by Euler steps of at most 0.02 of the norm, taken again at about half the length whenever a step raises the loss. A run is stopped after 4000 steps, and all runs of the four seeds arrive before that. The squared loss is half the squared distance to the one-hot label, averaged over the pairs. The seeds are 0, 1, 2 and 3. The constant $G^2$ of the lower bound is $16/3$ for this network.

> [!notation]
> - $A$, $D$ — the weights of the first layer: a row for each residue in the first and in the second place.
> - $V$ — the weights of the second layer: a row for each output.
> - $a$, $s$ — the two residues of an input pair.

## Remarks

- **What is proved and what is measured.** The theorem proves that the time to reach a margin grows at least exponentially in $r^3$. It does not say that the network generalizes near the same normalized margin at every norm, nor that the delay follows the bound up to a constant. Both are measured here. The normalized margin on arrival is nearly constant and not exactly: it is 6 to 11% larger at $r=48$ than at $r=32$. This raises the slope by 2 to 4%. The factor $r^{-4}$ in front of the exponential lowers it by about 7%, and the slow growth of the constant in front gives back another 1 to 3%. So the ratio is close to one partly because corrections of opposite sign cancel.
- **Why the cube.** If $\log T$ were linear in $r$, $r^2$ or $r^4$, the slope in $r^3$ from 40 to 48 would be 0.67, 0.82 or 1.22 times the slope from 32 to 40.
- **The third observation is a check and not a finding.** [[At a fixed norm the path of gradient flow depends on the norm and the temperature through the logit scale alone]] proves that the ratio is 2.25 exactly. Under the squared loss, 2.25 of the factor of at most 3 is that same change of clock.
- **The squared loss is tested over a short range.** Between $r=12$ and $r=18$ the exponential law found under the cross-entropy loss would also give a factor of only about 3. In runs that are not repeated with the site, the delay under the squared loss grows 5.4 to 7.4 times from $r=12$ to $r=28$. The change of clock alone gives 5.4, and $\mathrm{e}^{\bar\gamma r^3}$ would give more than 200.
- **The delay starts from partial generalization.** The four fitted networks have test accuracies between 0.04 and 0.40 under the cross-entropy loss. The delay is the rest of the way and not the whole of it.
- **More seeds, in runs that are not repeated with the site.** Of 30 seeds, each run for at most 4000 steps, all reach the test accuracy 0.8 at the three norms, with a slope between 0.967 and 1.01 times the margin and a delay that grows by $2.8\cdot10^8$ to $2.1\cdot10^{10}$. The accuracy 0.9 is reached by 28 at all three norms, with a slope between 0.887 and 1.01 times the margin, 0.979 in the median. The two others reach it at the norms 40 and 48 when they run longer, after $5\cdot10^9$ to $10^{10}$ times the lower bound, and not at the norm 32 in 60000 steps.
- **The other ranges are wider over these seeds**, and all of them hold together in 10 of the 30. The test accuracy after the fit is up to 0.55. The delay is $2\cdot10^8$ to $8\cdot10^8$ times the lower bound, and this factor changes by up to 2.2 times between the norms. The slope from 40 to 48 is 0.96 to 1.39 times the slope from 32 to 40, 1.05 in the median. Under the squared loss the test accuracy after the fit is up to 0.67, and the delay grows 2.2 to 3.9 times.
- **A second implementation agrees.** A program written separately, with its own random numbers and an adaptive integrator of fifth order, finds a slope between 0.90 and 1.02 times the margin in 66 further seeds, 0.976 in the median. On the four seeds of the experiment its delays differ from those of the Euler steps by a factor between 0.71 and 1.29.
- **Where it fails.** Below a norm of about 28 the law does not hold: the loss is then not small enough for its asymptotic form, and at the norm 24 many runs stop short of 0.9.
- **Earlier work.** The network is that of [[gromov2023grokking]] up to a constant factor, who saw it generalize late under gradient descent with the squared loss. With the cross-entropy loss, no weight decay and a free norm, [[lyu2023dichotomy]] (Appendix B.1) find that a two-layer ReLU network on modular addition can generalize exponentially later than it fits. With AdamW, [[khanh2026weightnorm]] and [[howe2026what]] (Section 6) measured a delay that grows exponentially with a held norm. What is added is the delay under gradient flow, its growth with the cube of the norm, and a slope that is close to the normalized margin.
- **Comparison with published runs.** With AdamW, weight decay, an embedding layer, a GELU activation, biases and 40% of the pairs modulo 59, [[khanh2026weightnorm]] fit the delay by an exponential of the norm itself. It grows 9 times while the norm grows by a factor of 1.35 (Table 1, learning rate $10^{-3}$). Their runs at larger norms are left out here, because rounding in single precision makes such runs generalize too early ([[khanh2026logit]], Section 5). The growth is far smaller than here. The runs differ in many ways, and which of them matters has not been tested. One is that AdamW divides each step by a running size of the gradient, so the theorem does not cover them. See [[Clamping the weight norm after memorisation makes grokking delay exponential in the held norm]].
- **What it does not decide.** [[Scaling of the logits after overfitting delays generalization under the cross-entropy loss]] says that the delay comes from updates that mostly scale the logits. The flow here has no such updates: the logits are made large from outside. So the runs show that large logits are enough to delay generalization, and they count neither for nor against that conjecture.
- **How far it reaches.** One task, one modulus, one width and one share of training pairs, chosen so that the runs are short enough to repeat on every change. Nothing here is about training with weight decay, in which the norm is free.
