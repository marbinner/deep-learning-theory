---
type: open-problem
summary: "What determines whether training a recurrent network on a delayed recall task creates distinct attractors or one slowly drifting trajectory?"
home: "[[Open problems]]"
prerequisites: ["[[Recurrent networks]]", "[[Dynamical systems basics]]"]
status: open
review: draft
---

> [!open]
> What determines whether training a recurrent network on a delayed recall task represents the remembered item at distinct stable attractors or along one slowly drifting trajectory?

## The question

A delayed recall task presents a cue or stimulus, leaves a delay with no task-relevant input, and asks a recurrent network to use the remembered item after the delay; the delayed activation, delayed cue-discrimination and frequency comparison tasks in this wiki are instances of this shape ([[Delayed activation task]], [[Delayed cue-discrimination task]], [[Frequency comparison task]]; [[kurtkaya2025dynamical]], Section S3.2; [[ichikawa2021short]], Section II.1). The question asks which properties of the task, the network and the training select between two broad forms of memory in the trained dynamics.

In the first form, **distinct attractors**, different remembered items are associated with different stable [[Fixed point|fixed points]] (or other separate attractors) of the recurrent flow, so the state settles near a memory-specific attractor during the delay ([[ghazizadeh2021slow]], Section 0.1). In the second form, **one slowly drifting trajectory**, the network does not create a separate stable attractor for each item: memory is carried by passage along a slow stable manifold, a slow-point bottleneck or a transient oscillation toward a shared attractor, and the state keeps moving, or drifts, during the delay ([[ghazizadeh2021slow]], Section 0.3; [[kurtkaya2025dynamical]], Section 3.1; [[ichikawa2021short]], Section III.1). The two forms are ends of a spectrum: a network can also combine fixed points with slow regions, or use a limit cycle whose long period mimics memory within the trial ([[kurtkaya2025dynamical]], Section 3.1; [[dinc2026ghost]], Section III.3).

None of the cited papers states this question as a precise conjecture or gives a condition that decides between the two forms ([[ghazizadeh2021slow]]; [[kurtkaya2025dynamical]]; [[dinc2026ghost]]; [[ichikawa2021short]]). What is missing is a statement of the boundary between them: which combinations of task structure, architecture, initialization, objective and optimization make multiple memory-specific attractors appear, and which make a single shared attractor with a slow trajectory appear instead. The results collected below identify several factors but come from different tasks, networks and analyses, so they do not yet form one phase diagram.

## What is known

### Several fixed points versus a single fixed point with a slow manifold

On a sequential pattern-matching working-memory task, [[ghazizadeh2021slow]] finds that optimized recurrent networks can encode memory in two different fixed-point mechanisms, one with several stable fixed points and one with a single shared fixed point and a slow stable manifold:

![[Trained recurrent networks on a delayed working-memory task show four mechanisms for memory]]

![[Direct fixed-point memory uses multiple attractors while indirect fixed-point memory uses a slow manifold of one fixed point]]

The two mechanisms have different functional profiles ([[ghazizadeh2021slow]]). Direct fixed-point memory persists under longer delays, while indirect fixed-point memory forgets, yet indirect fixed-point memory and limit-cycle memory tolerate much larger distracting noise on the stimulus:

![[Extending the delay erases indirect fixed-point memory but not direct fixed-point memory]]

![[Indirect fixed-point memory resists distracting stimulus noise better than direct fixed-point memory]]

The source also finds that properties of the initial connectivity bias which mechanism emerges: in particular, the variance of the feedback weights separates direct fixed-point encoding from indirect fixed-point and limit-cycle encoding ([[ghazizadeh2021slow]], Section 0.5):

![[Initial feedback variance biases the learned memory mechanism]]

### Slow-point manifolds, ghosts and shared limit cycles

A second line of work studies memory carried by a slowly moving trajectory rather than by several memory fixed points. On delayed activation and delayed cue-discrimination tasks, [[kurtkaya2025dynamical]] finds two mechanisms for generating the required neural sequence, a slow-point manifold and a limit cycle, and shows that the delay, the learning rate and whether the task has a post-reaction window determine which is learned:

![[Trained recurrent networks on delayed memory tasks use slow-point manifolds or limit cycles]]

![[Delay length, learning rate and post-reaction window select between slow-point and limit-cycle solutions]]

The slow-point mechanism is analyzed more finely by [[dinc2026ghost]], which defines a [[Slow point]] as a local minimum of the speed of the continuous-time flow at which the speed is nonzero, and a [[Ghost point]] as a slow point whose transverse directions contract. In a one-dimensional canonical model of a ghost point, the critical learning rate scales with an inverse power of the delay:

![[A canonical ghost model has a critical learning rate scaling inversely with the fourth power of the delay]]

The source also finds ghost points in trained recurrent networks on delayed cue-discrimination and delayed match-to-sample tasks, where memory can be maintained by slow passage near a ghost rather than by trapping the state in a stable attractor ([[dinc2026ghost]], Sections III.3 and IV.1):

![[Ghost points arise in trained recurrent networks on working-memory tasks]]

A related trajectory-based mechanism appears on the frequency comparison task of [[ichikawa2021short]], where the remembered frequency is encoded in the amplitude of a transient oscillation that drifts slowly toward a limit cycle shared by all input frequencies:

![[Transient oscillatory drift toward a shared limit cycle maintains short-term memory]]

The source of that result contrasts storing continuous information in transient oscillation with storing discrete memories in multiple fixed-point attractors, and reports that line attractors were not shaped by learning in its task ([[ichikawa2021short]], Section IV). This reinforces that the form of the memory can depend on the task's input and target structure, but it comes from a single task family.

## What a solution would have to show

A complete answer would give a criterion, or a phase diagram with its derivation, that takes the task and the training setup as inputs and specifies whether the learned memory uses distinct memory-specific attractors, one shared attractor with a slowly drifting trajectory, or a mixture. On the task side the criterion would have to say how the delay length and its variation, the number and continuity of possible remembered items, the presence of a post-reaction period and the noise in the input affect the outcome: the delayed cue-discrimination experiments of [[kurtkaya2025dynamical]] show that a short post-reaction window can remove slow-point solutions, while the frequency comparison task of [[ichikawa2021short]] shows a transient oscillatory solution for a continuous frequency value. On the training side it would have to include the learning rate and its relation to the delay, and the properties of the initial connectivity and feedback that [[ghazizadeh2021slow]] varies. On the architectural side it would have to distinguish the low-rank and full-rank recurrent networks used in these studies and say whether the result depends on width, rank, activation or the presence of noise.

Such an answer could be a theorem about a tractable family of recurrent networks, stating conditions under which the trained flow has a fixed point near each memorized item or instead has a single shared attractor with a slow invariant manifold, together with bounds on the delay over which the trajectory carries the memory. The one-dimensional ghost calculation of [[dinc2026ghost]] is a step of this kind, but it treats the slow-point bottleneck alone and does not include the competing formation of multiple memory fixed points. Alternatively, an empirical answer would have to vary the task and training factors within one network family and measure both the number of memory-specific attractors and the slow-manifold structure across the same experiments; the studies above vary different factors on different tasks, so their results cannot yet be placed on one comparison.

The results above also leave out what would connect the functional tradeoff to the mechanism question. [[ghazizadeh2021slow]] shows that direct fixed-point memory is persistent but more fragile to distracting noise than indirect slow-manifold memory, and [[ichikawa2021short]] shows that transient oscillation toward a shared limit cycle can be robust to neural noise. Whether a functional advantage of one mechanism is a cause of its selection during training, or only a consequence once it is learned, is not settled by any of these sources. A solution would also have to say whether and when a network changes from one mechanism to another during training, as the rank-two example of [[kurtkaya2025dynamical]] does when a slow-point manifold evolves into a limit cycle.

## Approaches tried

**Classify trained networks by forward simulation and vary the initial connectivity** ([[ghazizadeh2021slow]]). The paper trains 1,524 recurrent networks on a sequential pattern-matching task with a temporally restricted FORCE method, freezes trials at the end of the delay, and classifies the four mechanisms by autonomous forward simulation. It then varies connectivity gain, feedback variance and sparsity over a grid. It finds the four mechanisms and a strong effect of feedback variance, but every network is trained on one task with the same nominal delay and low-rank feedback, and the paper does not derive why the initial variance selects one mechanism over another.

**Derive scaling laws and build phase diagrams for slow points and limit cycles** ([[kurtkaya2025dynamical]]). The paper trains about 80,000 recurrent networks on delayed activation and delayed cue-discrimination tasks, analyzes rank-two latent flow maps, derives maximum learning rates for one- and two-dimensional toy models, and fits the scaling laws in full-rank networks while varying learning rate, delay and post-reaction period. It obtains phase diagrams for slow-point manifolds and limit cycles. Its distinction is between those two trajectory-based mechanisms, not between multiple memory-specific fixed points and a single slow manifold, and its toy models are low-dimensional approximations of the learned flow maps.

**Reduce the slow-point bottleneck to a normal form** ([[dinc2026ghost]]). The paper defines slow points and ghosts, reduces high-dimensional dynamics near a ghost to a one-dimensional canonical model on a delayed activation task, and derives the critical learning rate above which gradient descent enters a no-learning zone. It then identifies ghost points and slow points during training in rank-one, rank-two and full-rank recurrent networks on several working-memory tasks. The analysis explains how a slowly drifting bottleneck can be learned and how its optimization breaks down, but treats a single slow region rather than the formation of distinct memory attractors, and the exact critical-rate formula is for the canonical model.

**Analyze transient oscillation on a continuous comparison task** ([[ichikawa2021short]]). The paper trains a 256-unit recurrent network on a frequency comparison task, removes the second signal to observe the long-term dynamics, and uses principal-component trajectories, slow-point analysis and linearized perturbation analysis. It finds memory in the amplitude of a transient oscillation that slowly approaches a frequency-independent limit cycle, robust to neural noise because perturbations contract onto a low-dimensional manifold. The study is a detailed case study of one task family and training setup, with longer delays and other comparison signals as variations, and does not map how a change of task or optimizer would select a different mechanism.
