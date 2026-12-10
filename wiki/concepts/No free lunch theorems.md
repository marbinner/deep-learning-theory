---
type: concept
summary: "No learner generalizes on all problems, so the explanation must lie in the match between inductive bias and data."
home: "[[Generalization]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: established
review: draft
---

> [!claim]
> Averaged over all objective functions on a finite search space, every search algorithm has the same performance distribution; an algorithm that does better on one set of problems performs correspondingly worse on the rest, and how well any search algorithm performs is determined by how well it is aligned with the distribution that governs the problems on which it is run.

**No free lunch theorems** are a family of theorems about search and about supervised learning that say the same thing: there is no algorithm that is best on all problems. The theorems state that, averaged over all objective functions on a finite search space, every non-repeating black-box search algorithm has the same distribution of observed cost values, as [[igel2003recent]] and [[alabert2014nfl]] state it; [[wolpert2020nfl]] turns the same fact into a statement about distributions over problems, an algorithm that does particularly well over a set of distributions must do correspondingly poorly over the rest; and [[alabert2014nfl]] shows what happens on a continuum: there the condition for a free lunch is so strong that, for a measurable second-order process, only a constant one satisfies it (Theorem 3.9, with Corollary 3.10 removing the centering and scaling). The theorems matter to this wiki's question because [[wolpert2020nfl]] states that how well any search algorithm performs is determined by how well it is aligned with the distribution $P(f)$ that governs the problems on which it is run (lines 134-136), and that without arguing for a particular $P(f)$ biased towards the functions on which one's own algorithm performs well, one has no formal justification that that algorithm performs well (lines 184-186). That alignment is what the pages on inductive bias are about.

## Intuition

The theorems are about black-box search: an algorithm that evaluates a cost function at points it chooses one at a time and chooses each next point from the values it has seen. Over such an algorithm nothing is assumed but this rule; the way it picks its next point is its own. The comparison is over the objective functions of a finite search space, with no structure: every function from the search space to the cost values is a candidate, with the same probability.

A permutation of the search space relabels its points without changing any cost value, so it turns one candidate function into another and leaves the set of all candidates unchanged. An algorithm's whole behaviour is a function of the points it visits and their costs, so if the objective function is drawn uniformly, then relabeling the points of the problem the algorithm faces is the same as giving it a different problem: the algorithm cannot tell the two apart, and the distribution of the cost values it observes is the same in both. The sources state the theorems as summations over the functions and give no such symmetry argument, and [[igel2003recent]] sends the proofs of its Theorem 2.1 to the papers it cites (line 131). What [[alabert2014nfl]] does state is the conclusion: the law of the observed-value sequence is the same for every algorithm (its Theorem 2.1, lines 197-215), so the information about the performance measure that one gets after $m$ evaluations is the same no matter which algorithm one uses, and blind search performs as well as any other (its Definition 3.1, lines 305-320).

The corollary is the exchange of advantage. If the sum of the performances of two algorithms over all functions is the same, then an algorithm that is better than another on a subset of the functions is worse on the complement, by exactly the same amount. [[alabert2014nfl]] draws the lesson for practice from it: any proposal of a search algorithm, supported by a benchmark of functions in which it behaves well, should be accompanied by a study of the common features of the benchmark that help that algorithm beat the others (lines 712-715).

## The smallest model that shows it

The smallest model is two points, and the example is my own, worked through from the definitions: none of the sources gives it, and [[igel2003recent]]'s Example 1 (lines 148-156) is about which subsets of the mappings $\{0,1\}^{2} \to \{0,1\}$ are closed under permutation, not about two algorithms and their observed sequences. Let the search space be $\{1, 2\}$ and the cost values be $\{0, 1\}$, and let the objective function be drawn uniformly from all four functions: $(0, 0)$, $(0, 1)$, $(1, 0)$ and $(1, 1)$. Consider two algorithms that make two evaluations: algorithm $A$ evaluates the points in the order $(1, 2)$ always, and algorithm $B_1$ in the order $(2, 1)$ always. The observed-value sequence of each is the pair of cost values in the order it evaluated them. Algorithm $A$ sees the cost at $1$ first and the cost at $2$ second; algorithm $B_1$ sees the cost at $2$ first and the cost at $1$ second. Under the uniform distribution each algorithm sees each of the four sequences of observed values with probability $1/4$, and the law of the sequence is the same for the two algorithms, as the theorem says.

The two algorithms are the same on every function, and the example shows the theorem in its smallest form: the sequences each algorithm observes are determined by the order in which it evaluates, and under the uniform distribution the law of that sequence is the same for both, because the two orders are related by the permutation that swaps the two points of the search space.

## Formal statement

Four definitions fix the objects. The first is the search space and the cost function that the algorithm searches over.

![[Search space and cost function]]

The second is the class of algorithms the theorems compare: algorithms that evaluate the cost function one point at a time and never twice.

![[Black-box search algorithm]]

The third is what the algorithm observes, the sequence of cost values of its evaluations.

![[Observed-value sequence]]

The fourth is how the observation is turned into a number that says how well the algorithm did.

![[Performance measure (search)]]

The theorem itself: averaged over all objective functions on a finite search space, every algorithm has the same performance distribution.

![[Averaged over all functions of a finite search space, every algorithm has the same performance distribution]]

The theorem holds on a subset of the functions exactly when the subset is closed under permutation and every function in it is equally likely, which characterizes the sets over which a No Free Lunch result survives.

![[A set of functions closed under permutation is exactly the sets for which the equality holds]]

Let the distribution over objective functions vary over all distributions. Then an algorithm that performs better than another over a set of distributions performs correspondingly worse over the rest.

![[The exchange of advantage between two algorithms over the distributions of problems]]

The condition the theorems are usually stated under is the uniform distribution over all functions of a finite search space; [[igel2003recent]] gives the condition for an arbitrary distribution in its Theorem 6.1, that the distribution be constant on each histogram class.

![[Uniform distribution over all functions of a finite search space]]

## Evidence and limits

The theorems are proved, not measured: [[alabert2014nfl]] restates the discrete result in the language of probability, as Theorem 2.1 attributed to Theorem 1 of Wolpert and Macready, and does not prove it; [[igel2003recent]] states the sharpened version on subsets closed under permutation and the characterization of the distributions for which the equality survives, and names the proofs of the discrete result as those of the papers it cites. The statements are theorems of the wiki's sources, not claims about what any particular algorithm does on any particular problem.

The theorems have three limits that the sources state.

- **The uniform distribution is a tool, not a claim.** [[wolpert2020nfl]] says that the theorems should not be read as advocating the uniform distribution over problems: the distribution is used as a tool, to prove results concerning non-uniform distributions and to compare search algorithms without any direct assumption about the distribution over problems at all (lines 52-57).
- **The theorems are about black-box search, and an algorithm that chooses its points from something other than the cost values of the points it has visited is outside their setting.** The setting of [[igel2003recent]] is an algorithm that chooses its next point from the points and cost values it has seen, the target returning the cost value of a candidate solution as the only information (lines 80-91); [[alabert2014nfl]] says that different algorithms may perform better than others by exploiting better the model of the function they are given, unless there is a No-Free-Lunch theorem for that model (lines 118-120). The paper [[alabert2014nfl]] puts the point in the other direction: in the continuum the necessary conditions for an NFL theorem are stronger and far too restrictive to be found in practice, so in every practical situation there must be some information on the objective function that permits, in principle, choosing algorithms that perform better than pure blind search (Section 4).
- **The continuum is not the finite case.** [[alabert2014nfl]] shows that a measurable second-order stochastic process on the interval that satisfies the NFL property is constant (Theorem 3.9, lines 550-558), which is far from the finite case's equality of algorithms; without the hypothesis of measurability the paper's examples are processes with i.i.d. variables of any non-degenerate law and constant processes (Examples 3.4, lines 342-366), which measurability rules out (lines 684-692). The paper's own summary of its conclusion is that there are no No-Free-Lunch theorems for functions whose domain is the real number system, except for a few extreme cases, and that the theorem carries an additional mild technical condition, the existence of second-order moments, that the authors have not been able to remove (lines 100-104).

The theorems also do not say that no algorithm is ever better. They say that no algorithm is better on all problems: [[wolpert2020nfl]]'s exchange theorem is the precise form, an algorithm that is better over a set of distributions is worse over the rest, and the paper states that how well any search algorithm performs is determined by how well it is aligned with the distribution that governs the problems on which it is run (lines 134-136).

**No figure.** No figure of this wiki plots a search algorithm's performance distribution over all objective functions or the exchange of advantage between two algorithms; the figures that exist are simulations of least squares, random features, kernels, training dynamics and related settings, and none of them computes the quantity of a No Free Lunch theorem. The page therefore shows no figure.

## Relation to other ideas

- [[Inductive bias of architectures]] is the positive side of the same fact: an architecture's restriction to a class of functions is what makes an algorithm matched to some problems and not others. The No Free Lunch theorems say that no restriction is matched to all problems; the page says which restrictions buy which matches.
- [[Inductive bias of convolution]] and the equivariance pages are the same idea in geometry: the group of symmetries an architecture is built to respect is the structure the architecture exploits, and the No Free Lunch theorems are the reason that a symmetry can be exploited only on problems that have it.
- [[Bayesian deep learning]] and [[SGD as a Bayesian sampler]] are the positive statements that the theorems leave room for: a prior over functions is an assumption about which problems are likely, and [[wolpert2020nfl]] states that without arguing for a particular $P(f)$ biased towards the functions on which one's own algorithm performs well, one has no formal justification that that algorithm has good performance (lines 184-186).
- [[Minimum description length]] and [[Compression bounds]] are not covered by the papers of this page: the phrase "description length" occurs in [[igel2003recent]] (line 697) and in [[alabert2014nfl]] (line 803) only in the titles of works they cite, and neither paper states a claim about brevity or about compression. The relation between the theorems and those two pages is left to them.
- [[Generalization puzzle]] is not a question any of the four papers of this page states. What [[wolpert2020nfl]] does say about the relation between data and theory is its reading of the theorems for the scientific enterprise: if one scientist does a better job than another of producing accurate theories from data for one set of universes, the other does a better job on the rest, and this holds even when both sets of universes produced the same data (lines 376-391).