---
type: concept
summary: "How many labels a learner saves by choosing which examples are labelled, and when it saves none."
home: "[[Generalization]]"
prerequisites: ["[[Empirical risk minimization]]", "[[Excess risk]]"]
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> By choosing which examples to label, a learner can cut the number of labels from a power of the inverse error to one logarithmic in the passive sample complexity — in the realizable case exactly when the hypothesis class has a finite star number, and under Massart's noise with a known margin exactly when the class has a finite star number and diameter ([[puchkin2022exponential]], Theorem 1.4) — but under arbitrary noise, misspecification or an infinite star number (in the realizable case), active learning saves nothing over passive learning, up to logarithmic factors.

**Active learning theory** asks how many labels a learner needs when it may choose which inputs to have labelled. The setting is pool-based in all three sources below, though not the same pool: an inexhaustible stream of unlabeled points in [[hanneke2015minimax]] and [[puchkin2022exponential]], and a fixed set of $m$ instances given with a label budget in [[gonen2013efficient]], Section 3. In every case the learner requests labels one at a time, each request chosen from what the previous ones showed ([[puchkin2022exponential]], Section 1; [[gonen2013efficient]], Section 3); the goal the sources ask of the learner differs by result — a classifier with [[Excess risk|excess risk]] at most $\varepsilon$ with probability at least $1-\delta$ in the standard setting, exact labels of the pool in the greedy result, and excess Chow's risk in the abstention result. Passive learning draws the labelled sample in advance; the whole question is what adaptive labelling buys. The answer the theory gives has two halves. Where the structure of the class or the noise is favourable, the number of labels drops from a power of $1/\varepsilon$ to its logarithm — a nearly exponential saving, and one that matters because labels cost more than compute. Where the structure is unfavourable, no saving is available in the settings the sources state: the minimax number of labels is the same as passive learning's, up to logarithmic factors, in the realizable case with an infinite star number, under arbitrary noise and under misspecification (Kääriäinen's observations, quoted in [[puchkin2022exponential]]). The theory is a theory of *when* labels are cheap, and the negative half is as fixed as the positive one.

## Intuition

> [!notation]
> - $\varepsilon$ — the target excess risk: the error the learner is asked to reach, throughout this page.
> - $h$ — the margin of Massart's noise condition, as in [[Massart noise with a positive margin]].
> - $P$ — a distribution: the marginal distribution of the inputs in [[Bounded disagreement coefficient]], the distribution over the hypothesis class in the greedy result.
> - $\theta_{\mathrm{dis}}$ — the disagreement coefficient of the hypothesis class: the largest ratio of the probability of the disagreement region of the hypotheses within excess risk to that risk.
> - $\mathbf{s}$ — the star number of the hypothesis class: the largest number of points that can be separated one at a time by classifiers of the class around a common centre classifier, infinite when no such bound exists. The source writes it `\mathfrak{s}`.

The saving comes from labelling where the class is still undecided. After a few labels, the hypotheses of the class that agree with every label seen form the **version space**; a point on which all of them agree tells the learner nothing about which hypothesis is the target, so labelling it is wasted. The version-space algorithms of the cited papers query the disagreement region of the version space — the points on which the surviving hypotheses disagree ([[hanneke2015minimax]], Section 5.1; [[puchkin2022exponential]], Algorithm 3.2) — and the page's own reading of them is that this spends each label where it can still shrink the class. The distribution-dependent measure of how much such a region carries is the [[Bounded disagreement coefficient|disagreement coefficient]]: if the points on which any two nearly-optimal hypotheses disagree have little probability mass, each label resolves a lot, and the version space shrinks fast.

The distribution-free measure is the **star number** of the class ([[Finite star number]]): how many points can be separated one at a time by classifiers of the class around a common centre. In the realizable case, a finite star number gives label complexity logarithmic in the passive sample complexity, $O(\log\mathcal{M}_{\mathrm{RE}})$, and an infinite one $\Theta(\mathcal{M}_{\mathrm{RE}})$, the same as passive learning ([[hanneke2015minimax]], Theorem 3 and Section 6).

The noise decides whether the disagreement-region strategy can win at all. Under Massart's noise with a known positive margin ([[Massart noise with a positive margin]]), exponential label savings are possible for every input distribution if and only if the class has a finite star number and a finite diameter, the bound on how many points any two classifiers of the class can disagree on together ([[puchkin2022exponential]], Theorem 4.1 and Theorem 1.4). If the noise is arbitrary, Kääriäinen's observations give the negative results: no saving over the agnostic passive bound under arbitrary noise or under misspecification, and under bounded noise the savings are the realizable ones whenever the Bayes optimal rule is in the class. The smallest instance shows both sides at once: a single point whose label is a biased coin, a class of the two constant classifiers — any learner that must answer needs $\Omega(1/\varepsilon^2)$ labels to find the better one (a bound the paper cites from Anthony and Bartlett 2009, Lemma 5.1), while a learner that may abstain answers $\ast$ with no labels at all and is already within $\varepsilon$ in Chow's risk ([[puchkin2022exponential]], Example 1.1) — the smallest example of how the reject option helps; in general, abstention at a price below the loss of a random guess reaches the target risk with a number of labels logarithmic in the inverse error when the disagreement coefficient is bounded ([[Abstention restores exponential label savings without noise assumptions]]).

## The smallest model that shows it

The textbook example, and the one [[puchkin2022exponential]] opens with, is the class of threshold classifiers on the line in the realizable case: a classifier is specified by one threshold $t$, and the labels are $0$ below $t$ and $1$ above it. Passive learning needs $O(1/\varepsilon)$ labels to locate the threshold to [[Classification error|error]] $\varepsilon$, and a binary-search-based algorithm brings the number of requested labels to the exponentially better $O(\log(1/\varepsilon))$ ([[puchkin2022exponential]], Section 1); the source names binary search but does not spell out the mechanism — each label at a candidate point cuts the interval of still-possible thresholds in half — which is the writers' intuition for why binary search does it, and the same halving on a pool of size $M$ identifies any hypothesis of an ordered family with $\lceil\log M\rceil$ labels ([[gonen2013efficient]], the proof of Theorem 6). This is the smallest model that shows the effect — one parameter, no noise, and the whole saving is a factor $\log(1/\varepsilon)$ against $1/\varepsilon$.

The same class shows the other half. It has star number $2$, which is why it is "easy" ([[hanneke2015minimax]], Section 4 and the discussion after Theorem 3); its disagreement coefficient is bounded on the real line, and homogeneous linear separators in $\mathbb{R}^d$ have a bounded coefficient under the uniform distribution on the unit sphere (Hanneke, 2014; [[puchkin2022exponential]], Section 1); interval classifiers on the line have an infinite star number, and for them active learning's minimax label complexity is $\Omega(1/\varepsilon)$, no better than passive learning ([[hanneke2015minimax]], Section 6: with an infinite star number the active and passive complexities are of the same order, $\Theta(\mathcal{M}_{\mathrm{RE}})$). And the abstention example of [[puchkin2022exponential]] is the smallest example of how the reject option helps: a single point whose label is a biased coin, a class of the two constant classifiers — any learner that must answer needs $\Omega(1/\varepsilon^2)$ labels to find the better one (a bound the paper cites from Anthony and Bartlett 2009, Lemma 5.1), while a learner that may abstain answers $\ast$ with no labels at all and is already within $\varepsilon$.

## Formal statement

The statements below are the positive and the characterising results of the three sources, plus the algorithmic counterpart of the first; each names the assumption it holds under and the parts of the setup it does not depend on. The realizable case, where the labels are noiseless:

![[Realizable active learning saves labels exactly when the star number is finite]]

The characterisation under bounded noise, where the star number and the diameter of the class decide:

![[Exponential label savings under Massart noise need a finite star number and diameter]]

The escape from the negative results, with the reject option:

![[Abstention restores exponential label savings without noise assumptions]]

And the algorithmic counterpart in the realizable case — how close a practical greedy rule comes to the optimal learner:

![[An approximately greedy learner matches the optimal label complexity up to a log factor]]

## Evidence and limits

Every statement above is a theorem of a published paper, with its source and locator, and the quote of the source's own statement is kept under it. The negative half rests on lower bounds: Kääriäinen's $\Omega(1/\varepsilon^2)$ bound for arbitrary noise and, with deterministic labels, the $\Omega\!\left(\frac{R(f^{\star})^{2}}{\varepsilon^{2}}\log\frac{1}{\delta}\right)$ bound of his Theorem 3 for a class with infinite diameter (both quoted in [[puchkin2022exponential]]'s introduction and around its Theorem 4.1), and Theorem 10 of Hanneke and Yang (2015), by which the largest value of the disagreement coefficient at scale $\varepsilon$, over all distributions of the data, is $\min\{\mathbf{s},1/\varepsilon\}$; [[puchkin2022exponential]] reads it as $\theta_{\mathrm{dis}}(\varepsilon/h)\leq\mathbf{s}$ and combines it with its upper bound into the iff characterisation.

The limits are the ones the statements name. The Massart characterisation assumes the margin $h$ is known and the algorithm is improper: the classifier it returns need not be in the class, and whether proper learning can do as well is left open ([[puchkin2022exponential]], Remark 4.3). The greedy result is about a fixed pool in the realizable case, and its factor $\log(1/P(h))$ depends on the target's probability under the fixed distribution over the class. The abstention result measures Chow's risk, not the ordinary one: a guarantee with abstentions is a guarantee about a learner that may refuse, and the two risks agree when the classifier never abstains; under bounded noise the algorithm abstains rarely, with abstention probability at most $4\varepsilon/h$, and replacing abstentions by random guessing gives excess $R^0$ risk at most $2\varepsilon$ ([[puchkin2022exponential]], Proposition 3.6). None of the statements is about deep networks: the classes are classical (thresholds, halfspaces, finite VC classes), and the transfer to the deep-learning setting is an open question this page does not claim to answer.

## Relation to other ideas

This page's own framing reads active learning as [[Empirical risk minimization|empirical risk minimization]] with the sample chosen by the learner instead of drawn by nature; none of the three sources makes this identification — [[hanneke2015minimax]] mentions empirical risk minimization only as the passive method of Giné and Koltchinskii (2006) — but the passive side of every comparison above is, as that paper's Section 6 computes it, the passive minimax sample complexity of the same problem under the same noise model, defined on its own in the passive protocol where the labelled data are i.i.d. samples. The version-space strategy the page describes is the same object as the query strategies of the algorithms, and the disagreement region is the object whose size the [[Bounded disagreement coefficient]] measures. Within this wiki active learning sits under the [[Generalization]] hub as the theory of what a labelling budget can buy.