---
type: open-problem
summary: "If the student has fewer units than the teacher, which teacher features does gradient descent combine and which does it discard?"
home: "[[Open problems]]"
prerequisites: ["[[Online learning dynamics in teacher-student models]]"]
status: open
review: draft
---

> [!open]
> When a [[soft committee machine (definition)|soft committee machine]] student with $K_1 < M$ hidden units is trained by gradient descent on the noiseless outputs of a teacher with $M$ hidden units, which teacher features does each student unit come to represent, and which teacher features does the student discard?

## The question

No paper states this question as a conjecture, and the wiki holds no conjecture that answers it, so this page states none as published. What is missing for a precise statement is a description of the solution the training reaches: in the teacher-student [[Committee machine]] the student's units end at an [[Order parameters of a teacher-student model|overlap matrix]] $R$ between the student's and the teacher's weight vectors, and a solution would have to say which overlaps this matrix has when $K_1 < M$ — which teacher weight vectors each student unit comes to align with, whether several teacher units are combined into one student unit, and whether some teacher features receive no student unit at all — as a function of the two widths, the activation and the training algorithm.

The question is about the unrealizable regime, and the sources treat the two sides of the width comparison very differently. Every exact result about what the final overlaps are comes from [[goldt2020dynamics]], and that paper states its restriction outright: it analyses "student networks that have a larger number of hidden units $K\geq M$ than their teacher" (Section 1), and in its Appendix C, "students that have more hidden units than the teacher, $K\geq M$" (Appendix C). Its earlier-work survey says the same about the literature it generalises: previous analyses of first-layer-only training were "mainly in the case where the teacher network has the same number of hidden units and the student network, $K=M$" (Section 1). On the narrow side there is one classical statement and one recent calculation, neither of which says which features survive: [[On-line learning in soft committee machines]] derives the equations of motion of the overlaps "analytically for general $K$ and $M$" and applies them to "realizable, over-realizable, and unrealizable learning scenarios" (publisher's abstract), without reporting the structure of the solution in the unrealizable case; [[afanah2026annealed]] shows numerically that an unrealizable student keeps the specialization transition of a realizable one (the result embedded below), but measures only three aggregated overlap parameters, so which teacher unit each student unit aligns with is not measured there; the paper's cross-regime conclusion states only that in the specialised state each student unit learns a distinct teacher rule (Section IV). This page collects what each side knows and asks what the missing half would take.

## What is known

**The exact theory of the overlaps stops at the over-parameterised widths.** [[goldt2020dynamics]] proves that the expected learning dynamics of a finite-width two-layer student trained by one-pass SGD on teacher data follow closed ODEs in the limit of large input dimension, and computes the final overlaps and the final generalisation error from them:

![[The learning dynamics of a finite-width student follow closed ODEs in the large input dimension]]

Every result that paper derives from these ODEs assumes $K_1 \ge M$, and each says what the superfluous units do, which is a question the unrealizable case does not have. The learning path first shows a plateau on which every student unit overlaps every teacher unit equally, then a sharp fall as the units specialise:

![[A soft committee machine learns through a plateau before its units specialise]]

The final error of a first-layer-only student grows linearly in the number of superfluous units, each adding the error of one hidden unit that has no teacher unit to specialise to:

![[The generalisation error of a soft committee machine grows linearly with the number of superfluous hidden units]]

and when both layers are trained the extra units stop being harmful: they average their estimates of the same teacher unit, and the error falls with the width:

![[Training both layers of a sigmoidal student lowers its final generalisation error]]

![[Training both layers lets a two-layer student average its estimates of the teacher and lower its error with width]]

The same paper reports the one place where the structure of the solution changes with the activation rather than with the width: for ReLU networks the one-to-one specialisation of the sigmoidal case does not occur, and "instead of the one-to-one specialisation of sigmoidal networks, all student nodes have a finite overlap with some teacher node", because "it is much simpler to re-express the sum of $M$ ReLU units with $K\neq M$ ReLU units" (Section 2). The report is about ReLU units with $K\neq M$ under the paper's restriction $K_1 \ge M$, not about a student narrower than its teacher.

**At equal widths the plateau is a saddle, and the saddle knows about mismatched widths.** The earliest exactly solved dynamics of this model is that of [[On-line learning in soft committee machines]], whose overlap equations hold for general teacher and student widths and are applied to unrealizable scenarios as well as realizable ones; the published abstract states no result about which features the unrealizable student keeps. The structure of the plateau at equal widths was then computed by [[inoue2003online]] for $K_1 = M = 2$: the plateau forms around a saddle of the order-parameter equations, and it lengthens as the teacher's two weight vectors become more correlated,

![[The plateau of a soft committee machine lengthens as its teacher units become more correlated]]

That saddle is the point at which the student's units become interchangeable, and the source notes it "corresponds to the goal" in the degenerate cases where the two units of one network act as a single unit: "the case of `T_{1,1}=T_{1,2}`", the paper's condition that the two teacher weight vectors are fully correlated, "the teacher is a smaller network", and "the case that the student is a smaller network", where the two student vectors act as one (Section V); the student in the computation always has $K_1 = M = 2$ (Eq. (52)), and the paper gives these cases as properties of the equal-width saddle, not as a point of the mismatched widths.

**The unrealizable student keeps the transition, at least in the annealed approximation.** The closest published result to this page's question is the annealed study of the ReLU soft committee machine that covers every width ratio at a teacher much narrower than the input dimension. Its unrealizable case, $M/K_1 = 2$, shows the same second-order specialization transition near $\alpha_{\mathrm{c}} \approx 2\pi$ as the realizable one, "largely independent of $M/K$":

![[A narrow student keeps the specialization transition of its teacher]]

The same source reports that at a finite ratio of teacher units to input dimension no transition occurs at all, and the generalisation error decreases smoothly with the dataset size (Section III, Figure 3). What it does not say is how the student's $K_1$ units divide the teacher's $M$ features among them: the calculation minimises an annealed free energy over the three aggregated overlap parameters of Eq. (1), reports no per-unit overlap matrix for the unrealizable case, and names no training algorithm.

**Narrow students specialise when they have enough samples.** A replica analysis of one-hidden-layer networks with a large but narrow width, $1 \ll K_1 \ll N$ taken as the sequential limit of large input dimension first, gives the typical performance of both Bayesian and empirical-risk-minimisation estimators and finds a transition to a specialization phase, where the hidden units align with the teacher features, once the sample-to-parameter ratio is large enough ([[perezortiz2026narrow]], Sections 2.2 and 3). Its teacher and student have the same architecture, so the student is never narrower than the teacher there; the paper's widths are large yet much smaller than the input dimension.

## What a solution would have to show

A solution would have to say what the unrealizable student converges to, where the exact theory above says nothing:

- The final overlap structure for $K_1 < M$: which teacher weight vectors each student unit aligns with, whether teacher features are combined several-to-one, and which features receive no student unit — as a function of $K_1$, $M$, the activation and the algorithm. The results above give this only for $K_1 \ge M$ ([[goldt2020dynamics]], Sections 2 and 3) or not at all ([[On-line learning in soft committee machines]], [[afanah2026annealed]]).
- A statement about the algorithm, not only about the stationary points: [[goldt2020dynamics]] reports that, for linear and ReLU students with both layers trained, there exist student networks with better performance that are fixed points of the SGD dynamics but are not reached when SGD starts from small random weights (Section 1), while for sigmoidal networks SGD finds the denoising solution (Section 3) — a description of the solutions must say which of them gradient descent finds. The annealed result above minimises a free energy and supports no such claim.
- A distinction between what the activation allows and what the dynamics choose: the ReLU report of [[goldt2020dynamics]] shows that for ReLU students with $K_1 \ge M$ and $K_1 \ne M$ one-to-one specialisation does not occur and all student nodes have a finite overlap with some teacher node (Section 2), but the page cannot tell from the sources whether the same happens for a narrower student with sigmoidal units, or whether the unrealizable regime has its own plateau structure of the kind [[inoue2003online]] computes at equal widths.

No experiment on this page measures the final overlaps of an unrealizable student under gradient descent: the runs of [[afanah2026annealed]] minimise an annealed free energy, and the simulations of [[goldt2020dynamics]] are all at $K_1 \ge M$.

## Approaches tried

**Order-parameter equations for general widths, solved at equal widths.** [[On-line learning in soft committee machines]] averages over the inputs and the teacher to get first-order equations for the overlaps, "obtained analytically for general $K$ and $M$", and applies them to realizable, over-realizable and unrealizable scenarios; the published abstract reports no solution structure for the unrealizable case. [[inoue2003online]] went as far as an exact description of the plateau at $K_1 = M = 2$, showing it to be a saddle whose length grows as the teacher units become more correlated, and that natural gradient descent avoids it; it stopped at equal widths, where there are no superfluous units and the question does not arise: it computes the plateau at $K_1 = M = 2$ (Eq. (52)), and no source on this page computes the final overlap matrix of a student with $K_1 < M$.

**The exact theory of the over-parameterised side.** [[goldt2020dynamics]] proves the ODE description of the dynamics in the large input dimension, computes the plateau and the specialisation, the linear growth of the error in the number of superfluous units, and the denoising solution of training both layers — all under the stated restriction $K_1 \ge M$ (Sections 1 and 2, Appendix C). It also reports, for ReLU students with $K_1 \ne M$ and $K_1 \ge M$ — the example shown is $M=2$, $K=5$ (Figure 2b) — that specialisation is not one-to-one: instead of the one-to-one specialisation of sigmoidal networks, all student nodes have a finite overlap with some teacher node (Section 2). It stopped at the restriction: its results are stated for $K_1 \ge M$, and the paper gives no account of the narrower student.

**Annealed free energy across every width ratio.** [[afanah2026annealed]] minimises the annealed free energy of the ReLU soft committee machine at $M \ll N$ for the unrealizable, realizable, over-realizable and ultra-wide ratios, and finds the specialization transition survive in the unrealizable case at the same location, while it disappears at a finite teacher-to-input ratio. It stopped at the annealed approximation — exact only at high temperature, and inaccurate deep in the specialised regime by the source's own account — and its calculation reduces the overlaps to the three aggregated order parameters of Eq. (1) — the mean student-student overlap, the mean student-teacher overlap and the mean squared student-teacher overlap — so no per-unit overlap is reported.

**Replica theory of narrow students.** [[perezortiz2026narrow]] computes the typical performance of Bayesian and ERM estimators for one-hidden-layer networks with $1 \ll K_1 \ll N$, finds the specialization transition as a function of the sample-to-parameter ratio, and compares its predictions with runs of full-batch gradient descent and Langevin dynamics at $K_1 = 10$ and $N = 500$, which agree except in the metastable and planted-init regimes the paper reports (Section 3, Figures 2 and 3). It stopped at the realizable setting with the teacher and the student of the same architecture, and at the sequential limit — $N \to \infty$ first, then large $K_1$ — where joint scalings of the width with the input dimension are a consistent asymptotic extension rather than a controlled computation.

> [!notation]
> - $N$ — the dimension of the inputs. Here $N$ is an input dimension, not a width.
> - $M$ — the number of hidden units of the teacher.
> - $K_1$ — the number of hidden units of the student. Here it counts units, not a kernel.
> - $\alpha_{\mathrm{c}}$ — the critical load: the number of training samples per adjustable weight at which the specialization transition occurs.