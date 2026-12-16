---
type: open-problem
summary: "For which non-Gaussian input distributions can the replica prediction for the test error of a two-layer teacher-student model be proved?"
home: "[[Open problems]]"
prerequisites: []
status: open
review: draft
---

> [!open]
> For which distributions of the inputs that are not Gaussian can the replica prediction for the test error of a two-layer teacher-student model be proved, rather than computed and checked against simulations?

## The question

No paper states this question as a single conjecture, so the page states no conjecture of its own; what follows is the page's framing of the question, not a claim any source makes. What is missing is a proof: for a named non-Gaussian input distribution, a theorem that the test error of a two-layer teacher-student model equals the value the replica computation gives it, in the limit in which the sizes of the problem grow. The sources that come closest each reach one half of it and not the other. [[aubin2019committee]] prove the replica formula for the free entropy of a [[Committee machine (definition)|committee machine]] teacher on Gaussian inputs, under one unproved technical assumption ([[The replica formula for the free entropy of the committee machine is proved under an unproved balance assumption]]), and their Remark 3.2 says the hypothesis of Gaussian data can be relaxed to i.i.d. entries of zero mean, unit variance and finite third moment — but they do not prove the formula under that relaxation. [[gerace2021generalisation]] write the replica formula for a linear estimator on the non-Gaussian hidden manifold dataset and say it "is conjectured to be exact" and that "it remains a challenge to prove them rigorously in broader generality" ([[The generalisation error of a ridge-regularised linear model on the hidden manifold dataset has a replica formula]]). [[goldt2020hidden]] reduce the inputs of the hidden manifold model to a Gaussian model for the local fields of a two-layer network, but derive the reduction only up to fourth-order moments, leaving "the daunting higher order moments for a future formal proof of the GEP" (Appendix A.2), and build their equations of motion on it, which the source does not prove either.

The question is asked here in the terms of the hub that plans it, and the two corrections below are the page's reading of that wording, not a claim any source makes. First, "the replica prediction" is not one formula: the wiki holds it for the free entropy of a generalized linear model ([[Replica-symmetric free entropy of a generalized linear model]]), for the free entropy of a two-layer committee machine ([[The replica formula for the free entropy of the committee machine is proved under an unproved balance assumption]]), for the generalisation error of a linear estimator on structured data ([[The generalisation error of a ridge-regularised linear model on the hidden manifold dataset has a replica formula]]) and for the dynamics of a finite-width student ([[The learning dynamics of a finite-width student follow closed ODEs in the large input dimension]]). A proof for one does not give the others. Second, "non-Gaussian input distributions" is a wide class, and the sources that prove anything do so for i.i.d. entries or for inputs folded from a low-dimensional manifold; a distribution outside both — a Gaussian mixture, say, or inputs with a sparse covariance — is covered by no statement on this page. What a precise statement would fix is the class of input distributions, the teacher and student architectures, the learning rule and the limit, and the formula that the test error is proved to equal.

## What is known

**The Gaussian case is proved, for a committee machine, under three hypotheses on the model and one unproved technical assumption.** For a committee machine teacher on isotropic Gaussian inputs with a finite number of hidden units, the replica formula for the free entropy holds by adaptive interpolation, under the hypotheses (H1) to (H3) of the source — a prior of bounded support, a bounded twice-differentiable activation and i.i.d. standard Gaussian inputs — the technical Assumption 1, and the Bayes-optimal setting:

![[The replica formula for the free entropy of the committee machine is proved under an unproved balance assumption]]

Its Remark 3.2 extends the data hypothesis to i.i.d. entries of zero mean, unit variance and finite third moment by approximation, but that extension is not itself proved. The same interpolation method proved the replica formula for the free entropy of a generalized linear model with a random design of independent entries, which is the case $K=1$ of the committee machine — one layer, no committee:

![[Replica-symmetric free entropy of a generalized linear model]]

**The Gaussian dynamics is proved, for a different limit.** In the limit of large input dimension with a finite number of hidden units, the learning dynamics of a two-layer student trained by online SGD on Gaussian teacher data follows closed ordinary differential equations for its overlaps, with an error of order $1/\sqrt{N}$ on any finite time horizon. This is the theorem of [[The learning dynamics of a finite-width student follow closed ODEs in the large input dimension]] (source [[goldt2020dynamics]], Theorem 1.1); [[goldt2020hidden]] does not prove it but says that the analysis of online learning on Gaussian inputs "has recently been put on a rigorous foundation [55]", that [55] being that theorem:

![[The learning dynamics of a finite-width student follow closed ODEs in the large input dimension]]

The inputs here are standard Gaussian, and the theorem is about the dynamics, not about a replica formula for the free entropy.

**The non-Gaussian structured case is computed and partly proved.** For the hidden manifold model, the inputs lie on a low-dimensional manifold folded into the input space by a non-linearity, and the labels come from a teacher acting on the latents. Two statements hold there, and neither is proved: the first is the Gaussian equivalence, which the source derives only up to fourth-order moments and leaves the higher moments open, and the second is the system of equations that follows from it:

![[The hidden manifold dataset is equivalent to a noisy linear model for the local fields of a two-layer network]]

![[Online SGD on the hidden manifold model follows closed integro-differential equations for its order parameters]]

The first is the Gaussian equivalence for the local fields, derived in the source up to fourth-order moments; the second is the system of equations for the order parameters that follows from it, which the source checks against one simulation of the learning dynamics, with the initial conditions of the integration taken from that simulation (Section III.2.3), and says needs comparison with simulations to verify its accuracy (Section IV.3.1). For a linear estimator rather than a network, the replica formula for the generalisation error on the same dataset is conjectured exact:

![[The generalisation error of a ridge-regularised linear model on the hidden manifold dataset has a replica formula]]

## What a solution would have to show

The following is the page's own account of what a solution would have to do; no source states it as a list. A solution would have to reach what none of the above gives, doing one of the following and saying which:

- prove the replica formula for the test error of a two-layer teacher-student model for a named input distribution that is not Gaussian and not i.i.d. — the hidden manifold dataset is the known candidate, with its inputs folded from a low-dimensional manifold — in the limit in which the source states it, with the teacher, the student and the learning rule named, and with the formula written out. The conjecture above covers the linear estimator on that dataset, and its proof is open, as the source says: "It remains a challenge to prove them rigorously in broader generality" ([[gerace2021generalisation]], Section 2).
- prove the Gaussian equivalence of [[The hidden manifold dataset is equivalent to a noisy linear model for the local fields of a two-layer network]] beyond fourth order, which the source leaves to "a future formal proof of the GEP" (Appendix A.2 of [[goldt2020hidden]]), and from it the equations of motion of [[Online SGD on the hidden manifold model follows closed integro-differential equations for its order parameters]]: the source says that making its argument rigorous would require a proof of global convergence of the integro-differential equations of motion (29, 35, 38, 39) from random initial conditions, "a challenging mathematical problem that remains open" (Section IV.3.1).
- prove the replica formula of [[The replica formula for the free entropy of the committee machine is proved under an unproved balance assumption]] under the relaxed data hypothesis of its Remark 3.2 — i.i.d. non-Gaussian entries — or under Assumption 1 removed, which the source's own footnote says a later improvement of the adaptive interpolation method does for finite-rank models (refs [35, 36] of the source, a spiked-matrix model and a matrix-tensor model).

By this page's reading, what none of the results above gives is their combination: a non-Gaussian input distribution, a two-layer student trained by an algorithm rather than a Bayes-optimal posterior, and a formula for the test error that is proved rather than computed. Each half exists somewhere on this page; no single statement on it joins them.

## Approaches tried

**Adaptive interpolation.** [[aubin2019committee]] prove the replica formula for the free entropy of the committee machine by the adaptive interpolation method, the one-layer method of [[barbier2019optimal]] extended from one layer to two: an interpolation path, the variation of the free entropy along it, overlap concentration, a fundamental sum rule and matching bounds (Sections 5 and A of that paper). The proof needs Assumption 1, a monotonicity condition on the state evolution of the overlap, which the source calls technical and unproved; the same method proved the one-layer formula of [[Replica-symmetric free entropy of a generalized linear model]] without it. The proof stops at the Bayes-optimal setting, and at i.i.d. inputs: Remark 3.2 extends the data hypothesis to i.i.d. entries of zero mean, unit variance and finite third moment, but does not prove the theorem there.

**The Gaussian equivalence as a reduction.** [[goldt2020hidden]] reduce non-Gaussian structured inputs to a Gaussian model for the local fields — the [[Gaussian equivalence]] — and derive the learning dynamics from it; [[gerace2021generalisation]] state the same equivalence for a linear estimator, derive it from the replica method without proving it, and call the resulting formula exact by conjecture. The reduction is proved in neither: the first computes moments up to fourth order, the second states a replicated version of the equivalence and says that proving it is out of the scope of the present work, while showing that it arises from the replica method and checking its self-consistency numerically (Appendix B.2). The approach gives the formula and the equations, not their validity.

**Simulation.** Two of the three sources compare a formula with simulations of the model: [[gerace2021generalisation]] compares its generalisation formula with simulations of the model and of its Gaussian equivalent at dimension $d=200$ (Figure 1), and [[goldt2020hidden]] compares its order-parameter equations with a single simulation of the learning dynamics, with the initial conditions of the integration taken from that simulation (Section III.2.3), and says that its predictions need comparison with simulations to verify their accuracy (Section IV.3.1). [[aubin2019committee]] is different: its free entropy formula is a proved theorem, not a conjecture to be checked, and its numerics compare the state evolution of its AMP algorithm with the algorithm itself and evaluate the phase diagram (Section 4), rather than testing a replica formula against simulations. The question of this page is what a proof for the non-Gaussian case would add beyond such evidence.

> [!notation]
> - $N$ — the input dimension in the limit of [[The learning dynamics of a finite-width student follow closed ODEs in the large input dimension]]; the wiki's $d$ elsewhere.