---
type: open-problem
summary: "How does the number of examples needed to learn a repeated motif change when a network has local connections, shared weights or both?"
home: "[[Open problems]]"
prerequisites: ["[[Inductive bias of convolution]]", "[[Random hierarchy model]]"]
status: open
review: draft
---

> [!open]
> For a task whose label is determined by the same local motif repeated across the input, how many training examples $n$ are needed to learn it when a network has local connections, shared weights across positions, or both, with the other choices of the learning setup held fixed?

> [!notation]
> - $C$ — the number of classes in a random hierarchy model.
> - $q$ — the number of synonyms of a feature in a random hierarchy model.
> - $D$ — the depth of the hierarchy in a random hierarchy model.
> - $s$ — the branching factor of the hierarchy and the length of an input patch.
> - $P_{\star}$ — the characteristic sample size at which empirical frequencies of a patch distinguish its synonyms.
> - $\varepsilon$ — an approximation error.

## The question

A network has **local connections** when each unit reads only a small window of the input or of the previous layer, and it has **shared weights** when the same coefficients are used at every spatial position. A convolutional layer has both; a locally connected layer keeps the windows and gives each position its own coefficients; a fully connected layer has neither. [[poggio2017why]] separates the two ingredients in its discussion of hierarchical locality, stating that the exponential approximation advantage of deep networks for compositional functions comes from the locality of the constituent functions rather than from weight sharing, which would make all constituent functions at one level the same. [[cagnetta2023how]] studies a synthetic classification task built from local composition rules and compares networks with local windows and shared filters against fully connected networks that have neither, while its one-step analysis compares a single-patch network with a one-hidden-layer convolutional network that averages over all patches, varying weight sharing across patches.

No paper cited on this page states the question as a precise conjecture, and the wiki holds no conjecture that states it. The sources do not share one task: the approximation theorems of [[poggio2017why]] concern a hierarchical composition in which constituent functions at different nodes may differ, the random hierarchy model of [[cagnetta2023how]] draws a random local rule for each feature and applies it to non-overlapping patches, and the CIFAR-10 comparison of [[poggio2017why]] is run at a fixed training set without a sweep over sample size. A precise question is therefore missing both a common task and a matched comparison.

What is missing for a precise statement is chiefly a matched comparison of architectures. The convolutional and fully connected networks of [[cagnetta2023how]] differ in their connections, in whether filters are shared, and in their parameter counts; the comparison of [[poggio2017why]] on CIFAR-10 varies the sharing of filters while keeping the convolutional architecture, but reports accuracy at one fixed training set and no sample size. A precise statement has to name a task distribution, the motif size and number of repetitions, the four architecture classes (neither local nor shared, local only, shared only, and both), and the width, depth, parameter count, optimizer and regime held fixed.

## What is known

The evidence comes in three kinds: sample-complexity measurements on the random hierarchy model, an analytic one-step computation on the same model, and approximation and accuracy comparisons of hierarchical locality against weight sharing from [[poggio2017why]]. None measures the four architecture classes on one task at matched parameter counts, so none answers the question; each isolates part of it.

### Sample complexity on the random hierarchy model

The only opened source that measures a sample complexity for a task with a repeated local motif is the random hierarchy model of [[cagnetta2023how]]. Its two-layer fully connected networks, which have neither local receptive fields nor shared weights across patches, need a number of examples proportional to the total number of data, exponential in the input dimension:

![[Two-layer networks are cursed on the random hierarchy model]]

Convolutional networks of depth one more than the hierarchy, which have both local filters of the patch size and shared weights across positions, learn the task from a power of the input dimension in the measurements of [[cagnetta2023how]]:

![[Deep networks learn the random hierarchy model from polynomially many samples]]

A deeper fully connected network, without local filters of that kind or shared weights, also learns the task in the measurements of [[cagnetta2023how]], but its sample complexity carries an extra factor that is a power of the input dimension compared with the tailored convolutional network:

![[Fully connected networks need a larger sample complexity than tailored convolutional ones]]

Read together, the three measurements of [[cagnetta2023how]] say that depth alone breaks the curse of dimensionality in this model without either locality or sharing, while the combination of local filters and shared weights reduces the sample complexity by a polynomial factor in the tested setting. They do not compare a locally connected network without sharing, or a shared-weight network without local windows, on this task.

The same measurements of [[cagnetta2023how]] tie the sample complexity of the convolutional network to the emergence of invariance to exchanges of synonyms in its hidden layers:

![[Synonymic invariance emerges at the sample complexity of the random hierarchy model]]

### Isolating weight sharing in a one-step analysis

[[cagnetta2023how]] also derives a characteristic sample size from a signal-versus-noise balance on single input patches, $P_{\star} \simeq C q^D$ in the large-numbers limit, and studies a one-step gradient-descent computation on a single patch in which a two-layer network becomes invariant to level-$1$ synonyms at that sample size. Extending the same computation to all patches by replacing the single-patch network with a one-hidden-layer convolutional network changes the sample size not at all in the source's scaling argument:

![[Weight sharing does not change the sample size for synonymic invariance in the one-step setting]]

This is the one place in the opened sources where weight sharing is varied while the task, the local patch and the one-step rule are held fixed. The result is confined to a single level of the hierarchy, to one step of gradient descent, and to the Gaussian-readout mean-field setting; the source itself says that whether end-to-end training attains the smaller sample size of clustering remains open (Section III.3 of [[cagnetta2023how]]).

### Approximation and fixed-data comparisons of locality and sharing

[[poggio2017why]] studies a target built as a binary tree of functions of two variables, where functions at different nodes can differ; its Theorem 2 shows that a deep network with the same tree architecture and separate weights at every node reaches a uniform approximation error with a number of units that no longer has the input dimension in the exponent:

![[A hierarchical target needs epsilon to the minus 2 over s units of a deep network]]

Because no weight sharing is assumed in that theorem, it is a statement about hierarchical locality alone: the same constituent function need not be used at different nodes, and the source's Figure 1 caption says that weight sharing would identify all constituent functions at one level. The theorem is an approximation result for weights chosen from the target, not a bound on the number of examples needed by a trained network ([[poggio2017why]], Section 3.4 and Section 8).

The same source reports an empirical comparison on CIFAR-10 in which two five-layer convolutional networks, one with shared filters and one with different filters at each spatial location, are compared with shallow and five-layer fully connected networks ([[poggio2017why]], Section 4.1):

![[In a CIFAR-10 comparison, local filters with or without weight sharing outperform shallow and non-local networks]]

The comparison keeps local receptive fields in both convolutional variants and varies only weight sharing, while the fully connected baselines have neither; the source reports only that models with hierarchical locality outperform the shallow and hierarchical non-local networks at a fixed training set, not the number of examples at which each succeeds ([[poggio2017why]], Figure 6).

A different cut at the two choices comes from the wide Bayesian limit: [[In the wide Bayesian limit without pooling weight sharing changes nothing]] states that, without pooling, the Gaussian process of a convolutional network equals that of a locally connected network with the same topology; and [[On a linear teacher with weight sharing a finite convolutional network beats its Gaussian process]] records a finite convolutional network beating its infinite-channel limit in a linear teacher-student model, with the gap attributed to feature learning that weight sharing enables. Neither statement, unlike the results of [[poggio2017why]] and [[cagnetta2023how]] above, is a sample-complexity statement.

Unlike the random-hierarchy problem of [[cagnetta2023how]], the sample-complexity results collected on [[Sample complexity of invariance]] are for kernel ridge regression with a symmetry built into the kernel, where for a finite group acting efficiently on the manifold an invariant target's effective sample size is multiplied by the size of the symmetry group, while a group of positive dimension instead gains a volume factor and a reduction of the manifold's dimension. They concern a global invariance of the target and not local connections or shared filters, so they do not address the repeated-motif question, though they show the form an exact sample-complexity gain from built-in structure can take.

## What a solution would have to show

A solution would have to fix a repeated-motif task and compare architectures that separate the two ingredients. On the random hierarchy model of [[cagnetta2023how]], for example, one would need a controlled comparison of four classes of networks at matched depth, width, parameter count, optimizer and regime: fully connected, locally connected without sharing, weight-sharing without local windows if that class is specified, and both. The statement would be a bound or measurement of the number of examples $n$ needed to reach a given test error, with the motif size $s$, number of repetitions, number of synonyms $q$ and depth $D$ varied, and with the effect of local connectivity alone and of sharing alone measured rather than inferred from a confounded contrast between a convolutional and a fully connected network.

A solution would also have to separate approximation from statistical learning. [[poggio2017why]] proves approximation rates for a deep network with a binary tree of local constituent functions and no weight sharing, and its CIFAR-10 comparison measures accuracy at a fixed training set; neither gives the number of examples at which a trained network reaches a target error. A sample-complexity answer would need either a generalization bound or a lower bound for a training rule, or a sweep over training-set size with error curves as in [[cagnetta2023how]], and would need to say whether any gain comes from fewer parameters, from the optimization finding a better solution, or from the hypothesis class itself.

The sources point to three specific gaps. In the random hierarchy model, weight sharing was varied only in the one-step setting extended from one patch to all patches, where it did not change the sample size for synonymic invariance, while the end-to-end comparison changed local connectivity and sharing together, and the source leaves open whether end-to-end training can reach the smaller sample size of clustering ([[cagnetta2023how]], Section III.3). In the binary-tree setting, the approximation theorem assumes no sharing at all, so it says nothing about sharing, and the CIFAR-10 experiment changes sharing at fixed data without measuring sample size ([[poggio2017why]], Sections 3.4 and 4.1). A solution would also have to say which of these settings generalizes to the other: a binary tree of constituent functions at different nodes and a repeated motif with the same local rule at every position are different tasks, and the sources supply no theorem or experiment that places the two on one sample-complexity scale.

No figure illustrates this question: none of the figures of `dlt figures` plots a sample-complexity comparison of local connections and weight sharing, and a figure showing what no cited statement says would be original research ([[cagnetta2023how]], [[poggio2017why]]).

## Approaches tried

- **Sample-complexity measurements on the random hierarchy model** ([[cagnetta2023how]], Section II, Appendix F, Figures 2–4 and 13). They compare two-layer fully connected networks with depth-$(D+1)$ convolutional networks and deeper fully connected networks on the same synthetic task, and stop at the confounded contrast: no locally connected network without sharing is trained, and the sample complexity is measured rather than proved for trained networks.
- **Signal-to-noise and one-step analysis** ([[cagnetta2023how]], Section III and Appendix C). It derives the characteristic sample size $P_{\star} \simeq C q^D$ from the balance of local signal and sampling noise, computes how a single-patch two-layer network learns synonymic invariance in one gradient step, and extends the calculation to all patches with shared filters, finding no change in sample size. It stops at a scaling argument on one level with one step of gradient descent, and the source says the question of whether end-to-end training attains the clustering sample size remains open.
- **Approximation of hierarchically local compositional functions** ([[poggio2017why]], Section 3.4, Theorem 2). It constructs deep binary-tree networks with independent weights at the nodes and shows a uniform error $\varepsilon$ with $O((d-1)\varepsilon^{-2/s})$ units, against $O(\varepsilon^{-d/s})$ for a shallow network, while the source states that no weight sharing is assumed and that locality of constituent functions is the source of the exponential advantage. It stops at approximation with weights chosen from the target, not at training or sample complexity.
- **Fixed-data comparison of weight sharing** ([[poggio2017why]], Section 4.1, Figure 6). It trains five-layer convolutional networks with and without weight sharing and two- and five-layer fully connected networks on CIFAR-10 for 60 epochs, and reports that models with hierarchical locality significantly outperform shallow and hierarchical non-local networks. It stops at accuracy at a fixed training set, gives no sample sizes or test-error numbers in the text, and reports neither the optimizer nor the initialization.
- **Wide-limit and feature-learning analyses** (recorded in [[In the wide Bayesian limit without pooling weight sharing changes nothing]] and [[On a linear teacher with weight sharing a finite convolutional network beats its Gaussian process]]). They isolate weight sharing in an infinite-width prior and in the feature learning of a finite convolutional teacher-student model, showing where sharing does nothing at initialization and where the source attributes a finite-width gap to feature learning; they do not measure the number of examples needed on a repeated motif, unlike the measurements of [[cagnetta2023how]].
- **Built-in invariance in kernel ridge regression** ([[Sample complexity of invariance]]). Exact rates for invariant kernels show that for a finite group the effective sample size is multiplied by the size of the symmetry group, with a matching minimax lower bound, but the setting is global symmetry of a kernel method, not local connectivity or weight sharing in a trained network; it therefore sets a baseline for what an exact symmetry saving looks like rather than answering the question posed by [[cagnetta2023how]] and [[poggio2017why]].
