---
type: phenomenon
summary: "Generalization that arrives long after the training data has been fitted."
home:
  - "[[Phenomena]]"
  - "[[Scale and emergence]]"
  - "[[Training dynamics]]"
prerequisites: []
frameworks: []
models: ["[[Modular arithmetic tasks]]"]
architectures: ["[[Transformers]]"]
status: partial
review: draft
---

> [!claim]
> On small algorithmic tasks, a network can fit its training data almost perfectly while validation accuracy stays at chance, and only much later, after a long plateau, does validation accuracy rise to the level of training accuracy. Weight decay controls when this happens.

**Grokking** is the name that [[power2022grokking]] gave to this delayed rise in held-out performance. In their experiments a small transformer is trained on a small table of binary-operation equations, such as division modulo 97: the training accuracy reaches almost one after a thousand optimization steps, while validation accuracy stays near chance for another two orders of magnitude, then climbs to almost one. The training and validation curves are decoupled for a long stretch in which the training loss is already near zero. The effect matters for two reasons. It separates fitting from generalizing more sharply than the usual learning curve does, and it gives a small, repeatable setting in which to ask which of the many interpolating solutions training selects. It is a different phenomenon from [[double descent]], which is a non-monotonicity in test error as model size or training time grows; the two can appear in the same run, but grokking names the late improvement itself.

## The phenomenon

The original report varies the algorithmic task, the fraction of the table used for training, the optimizer and the training budget, and finds delayed generalization in a range of settings.

![[Grokking on small algorithmic datasets]]

Several features of the observation recur in later work.

- The delay is longest when the training set is close to the smallest size on which the network generalizes ([[power2022grokking]]). With more data the training and validation curves move together; with too little data the network memorizes and does not generalize within the budget ([[nanda2023progress]]).
- Weight decay shortens the delay and, in some settings, is needed for it to happen at all ([[power2022grokking]]; [[nanda2023progress]]).
- The rise in validation accuracy can be sharp on a logarithmic time axis while the training loss has been near zero throughout ([[nanda2023progress]]).

The rest of the training run is not featureless. Work on small transformers trained on modular addition finds that the weights move toward a generalizing mechanism long before validation accuracy rises, and that the visible jump coincides with the removal of a memorizing component ([[nanda2023progress]]). That is the subject of the next two sections.

## The smallest model that shows it

The smallest model in which the delay can be computed exactly is linear regression. Take a linear model with squared loss and a training set that can be fitted exactly. The set of parameter vectors that fit it is then an affine subspace. Unregularised gradient flow from an initialization reaches the projection of that initialization onto the subspace, which depends on where training started. With a small weight decay, the flow first follows the same trajectory, and then, after a time of order $1/\lambda$, it drifts within the subspace toward the interpolant of smallest norm. The first interpolant and the last generally differ, and the second is the one with the smaller parameter norm.

The same behaviour is a theorem for any smooth objective, not only for linear regression.

![[Grokking is a two-timescale phenomenon driven by weight decay]]

The theorem describes two timescales. On the fast timescale the regularized flow is indistinguishable from the unregularized one, so the training loss falls as it would without weight decay. The fast flow comes to rest on a manifold of stationary points. On the slow timescale, of order $1/\lambda$, weight decay moves the parameters along that manifold toward smaller norm. The visible delayed change is the second phase; the first phase is the interpolation that happens before it.

The mapping to the experiments is the following. Weight decay selects, among the parameter vectors that fit the training data, one of small norm, and it does so only after the fit has been reached. When the initialization is large, the interpolating solution reached first has a large norm and the second phase is long; when the initialization is small, the first solution already has a small norm and there is little delay. This is consistent with the role of weight decay in the small transformer experiments, but it is not a proof about them: the theorem concerns the limit of vanishing weight decay and an abstract objective, not a feature-learning network on a finite algorithmic task. It also assumes that the unregularized flow is bounded, which excludes the classification settings in which the iterates diverge because the data can be separated perfectly. The theorem is therefore the cleanest model in which the delay has a cause, not a theory of grokking in deep networks.

## Explanations

Two explanations are available, at different levels of description. They are not rival accounts of the same quantity: one says what computation the network learns, the other says why the optimization takes so long to reach it.

**The computation: a Fourier circuit.** In the modular addition task, the network that generalizes does not store the training pairs. It learns to add by rotating: it maps each residue to sines and cosines at a few key frequencies, composes the rotations with trigonometric identities, and reads out the candidate sum by constructive interference.

![[Transformers on modular addition learn Fourier multiplication]]

**The dynamics: circuit formation before cleanup.** The paper that reverse-engineers this circuit also defines progress measures that make the delay legible. The restricted loss keeps only the key frequencies of the logits; the excluded loss removes them. The first falls as the generalizing circuit forms, and the second rises as the network stops relying on memorization. Training then splits into three phases, in which the generalizing circuit is complete before the test loss moves and the test loss moves during cleanup, when weight decay removes the memorizing part.

![[Grokking passes through memorization, circuit formation and cleanup]]

This is a concrete answer to the question of what the network is doing during the plateau: it is not stuck, it is gradually amplifying a structured solution and then discarding a large-norm memorizing one. It also explains why the rise can look abrupt in a log-scale plot while the underlying quantities change smoothly. The explanation is specific to tasks whose generalizing algorithm has a sparse Fourier description; it does not by itself say what the analogue is for a natural-language task.

**The optimization: slow norm reduction.** The theorem of [[Grokking is a two-timescale phenomenon driven by weight decay]] formalizes the intuition behind the cleanup phase: weight decay does not merely add noise, it adds a slow drift along the zero-training-loss set toward smaller norm. The three empirical phases and the two mathematical phases are compatible: circuit formation and cleanup both happen during what the theorem calls the slow phase, and the theorem measures the norm rather than the network's internal algorithm. What would tell them apart is a run in which the circuit forms while the norm is already at a minimum of the constrained problem, or one in which the norm falls without a generalizing circuit. The former would be consistent with the mechanistic account and outside the regime in which the optimization account predicts a late change; the latter would point to norm reduction that does not by itself produce generalization.

**The slingshot.** An alternative account, which [[nanda2023progress]] describes in its Section 2, attributes grokking without explicit regularization to an optimization anomaly called the *slingshot mechanism*, which may act as an implicit regularizer. In the modular addition experiments the slingshot is often present in multi-layer transformers, but it is not necessary: many one-layer runs grok without it when weight decay is present ([[nanda2023progress]], Appendix D.2). A run that groks with weight decay but without slingshots therefore does not support an explanation that requires the anomaly.

## How robust is it?

The general shape is robust across the algorithmic tasks in which it was first reported: binary operations on the integers modulo 97 and on the symmetric group, several optimizers and dataset sizes, and three random seeds in the main comparisons ([[power2022grokking]]). Weight decay improves data efficiency more than the other interventions tried, but some generalization also occurs with full-batch optimizers and models without weight or activation noise at high data fractions.

In modular addition the evidence is broader. Grokking occurs for a two-layer transformer and for other primes, with the timing depending on the prime and the amount of data; sufficiently much data removes the delay entirely, and too little data prevents generalization within the budget ([[nanda2023progress]], Appendix C.2). The same paper reports delayed generalization on three further tasks, 5-digit addition, repeated subsequences and a skip-trigram task, when the data is restricted, and not when fresh data is seen at every step (Appendix D.3).

Weight decay is not the only regularizer that can produce the effect in this setting, but not every regularizer does.

![[Weight decay or another regularizer is needed for grokking in modular addition]]

There are limits to the robustness. The experiments are small transformers on synthetic tasks, and the papers cited here do not establish that grokking is the mechanism behind late generalization in large models trained on natural data. The theoretical account requires a bounded unregularized flow, so it does not cover the separable classification problems in which unregularized training diverges. And the mechanistic analysis is a hand reverse-engineering of one circuit; its transfer to other tasks is an open question rather than a demonstrated fact.

## What is not understood

> [!open] What is still missing
> - **When it happens.** The mechanistic paper defines progress measures but says it lacks a general notion of criticality that would predict the timing of the transition before it occurs ([[nanda2023progress]], Section 6).
> - **Whether the norm is the cause.** The optimization theorem reduces the parameter norm after interpolation. It does not imply that the test risk falls, and the step from smaller norm to better generalization remains a correlation in the experiments rather than a consequence of the theorem ([[boursier2025theoretical]]).
> - **Whether one mechanism covers all cases.** The Fourier circuit is specific to modular arithmetic. Which tasks have an analogous structured solution, and how a network finds it, is not known in general.
> - **The role of the initialization and the optimizer.** The theory predicts that large initializations produce a long second phase and small ones do not; systematic tests of this prediction on the algorithmic tasks, and of how adaptive optimizers change it, are not settled by the papers read here.
> - **The boundary with ordinary overfitting.** Why some runs generalize late and others only memorize is understood in the settings above, but not as a general account of which interpolating solution a training run selects.

## See also

- [[Double descent]], for the non-monotonicity of test error with capacity and training time.
- [[Abrupt transitions in training]], for the broader class of plateaus followed by rapid changes.
- [[Implicit bias of gradient descent]], for which interpolating solution the optimizer selects.
- [[Weight decay]], for what the penalty does beyond shrinking the norm.
- [[Lazy and rich regimes]], for the initialization-dependent regimes that the optimization account invokes.
