---
type: concept
summary: "Whether an algorithm that sees strings of an unknown language can eventually produce only new valid strings, and what that costs in breadth."
home: "[[Scale and emergence]]"
prerequisites: []
frameworks: []
models: []
explains: []
status: partial
review: draft
---

> [!claim]
> Every countable collection of infinite languages over a countable universe admits an algorithm that, after seeing enough strings of an unknown target language, outputs only new strings of that language, even against an adversarial enumeration. Requiring the generator to cover the whole language, however, is impossible for some collections, and in a statistical model no generating algorithm whose membership oracle problem is decidable achieves breadth at any rate from a non-identifiable collection that is non-trivial for generation, unless negative examples are available.

**Language generation in the limit** is an algorithmic model of learning to generate strings of an unknown language from positive examples alone. Kleinberg and Mullainathan introduce it in [[kleinberg2024language]] by changing the goal of the classical Gold–Angluin problem of [[Identification in the limit (definition)|identification in the limit]]: instead of naming the target language, an algorithm sees a growing sequence of strings of that language and must eventually output new strings that belong to it and have not been seen. The contrast is sharp. Identification in the limit is impossible for most familiar countable collections of languages, such as regular or context-free languages, whereas generation in the limit is possible for every countable collection of languages. Later work by [[charikar2024exploring]] and [[kalavasis2024limits]] studies stronger generation guarantees, the cost of breadth, and the statistical rate at which valid generation can be achieved.

## Intuition

At any step the algorithm has seen a finite set $\mathcal{S}_t$ of strings and knows only that the target language contains them. Among the candidate languages, it can discard those inconsistent with what it has seen. A reasonable strategy is to output a new string that lies in every language still consistent with $\mathcal{S}_t$: such a string is guaranteed to be valid whatever the target is. The intersection of all consistent languages is the closure of $\mathcal{S}_t$ (Section 3 of [[kleinberg2024language]]). In the simplest finite-collection example, once enough strings have appeared the closure becomes infinite, and the algorithm can enumerate its new strings forever.

For an infinite collection the closure need not become a fixed infinite set. The key observation of Kleinberg and Mullainathan is that the algorithm can instead generate from a *critical* consistent language: a language that is contained in every earlier consistent language. As the enumeration proceeds, the true language eventually becomes critical and stays critical, and beyond some finite index every critical language with a larger index is a subset of the true language. Generating from the largest-index critical language therefore becomes safe after finitely many steps, without the algorithm ever knowing which candidate is the target. The price is that those critical languages can become thinner and thinner subsets of the target, so the algorithm may end up generating only from a narrow part of the language.

## The smallest model that shows it

Take a finite collection $\mathcal{C}$ of languages and suppose the target has been enumerated enough times that the algorithm has seen a set $\mathcal{S}_t$ of distinct strings. Consider the closure $\langle\mathcal{S}_t\rangle$: the intersection of all languages in $\mathcal{C}$ that contain $\mathcal{S}_t$. If the largest finite intersection of a subcollection of $\mathcal{C}$ has size $q-1$, then any $q$ distinct strings in the target are contained in a subcollection whose intersection already has at least $q$ elements, so that intersection cannot be finite. Hence $\langle\mathcal{S}_t\rangle$ is infinite, and every string of $\langle\mathcal{S}_t\rangle\setminus\mathcal{S}_t$ is guaranteed to be a new string of the target language. The resulting sample bound is uniform over the target language and the enumeration order, as stated in [[Every finite collection of languages has a uniform sample bound for generation]] (Section 6 of [[kleinberg2024language]]).

With two languages, the same mechanism shows the tension with breadth: if the two languages have a finite intersection, after seeing one more string than its size only the true language remains consistent and the algorithm can generate from it; if their intersection is infinite, it can generate from that intersection forever. But deciding which case holds is exactly what makes the problem hard with only membership queries, and it is also the reason the algorithm below needs more than the naive intersection of all consistent languages.

## Formal statement

The task, and its statistical counterpart, are fixed by two definition notes.

![[Language generation in the limit (definition)]]

![[Statistical language generation (definition)]]

### Online generation and its stronger variants

The first theorem shows that the task is solvable for every countable collection in the adversarial model of [[kleinberg2024language]].

![[Every countable collection of languages can be generated in the limit]]

For a finite collection the guarantee can be made uniform over the target language and the enumeration order.

![[Every finite collection of languages has a uniform sample bound for generation]]

[[charikar2024exploring]] strengthens the guarantee to a bound that depends only on the collection and the target language, not on the order in which the adversary lists the strings.

![[Every countable collection of languages can be non-uniformly generated in the limit]]

Unlike the original algorithm, this non-uniform algorithm cannot be implemented with membership queries alone.

![[No membership-query algorithm non-uniformly generates every countable collection]]

### Exhaustive generation

Requiring the generator to be able to stop receiving input and still produce the whole target language leads to a strong impossibility and an exact characterization.

![[Exhaustive generation is impossible for a countable collection of regular languages]]

![[A collection is exhaustively generatable exactly when it satisfies Weak Angluin's condition with existence]]

### Statistical generation, rates, and breadth

In the statistical model of [[kalavasis2024limits]] the algorithm receives independent samples from a unknown distribution supported on the target language. Consistency without breadth is possible at an exponential rate for every countable collection.

![[Every countable language collection has a consistent generator with exponential rate]]

[[kalavasis2024limits]] show that requiring breadth in addition forces an identification-like barrier for generators whose support membership is decidable. The unconditioned impossibility is stated for non-identifiable, non-trivial collections; the same conclusion holds in the online setting (Theorem 3.5 of the source).

![[For a non-identifiable collection no generator with decidable membership oracle problem achieves breadth]]

The class of generators to which this obstruction applies includes token-by-token generators, and in particular next-token language models.

![[The membership oracle problem is decidable for every token-by-token generator]]

## Evidence and limits

The proofs are computability and combinatorial arguments, not experiments. For the positive theorem of Kleinberg and Mullainathan, the algorithm works by enumerating the critical languages at each step, and its waiting time can be arbitrarily long for an adversarial order of enumeration; Charikar and Pabbaraju describe the closure-based algorithm behind the non-uniform bound as greedy over the consistent languages and able to use a stronger oracle than membership queries (Sections 3 and 4 of [[charikar2024exploring]]). Their lower bound shows that this extra power is essential: even for two languages there is no deterministic membership-query algorithm with a non-uniform guarantee, because the adversary can keep both languages consistent until the algorithm commits to a string and then choose the other language as the target.

The negative results for breadth have two different flavors. Charikar and Pabbaraju give an explicit countable collection of regular languages for which exhaustive generation in the limit is impossible (Theorem 3), and then characterize exactly which collections admit it via Weak Angluin's Condition with Existence (Theorem 4). For a collection that satisfies the condition, sufficiency needs an oracle deciding whether $L_i\setminus L_j$ is finite, or computable witness sets with membership queries (Propositions 6.2 and 6.3). Their Example 9 shows that exhaustive generation is implied by generation with breadth yet does not imply identification or generation with breadth: a collection can be exhaustively generated and still not be identifiable in the limit or generated with breadth (Claim 5.2). Kalavasis, Mehrotra and Velegkas approach the same tension statistically: for a non-trivial, non-identifiable collection, every generator with decidable membership oracle problem fails to achieve breadth at any rate, while consistent generation without breadth still runs at the optimal exponential rate $\mathrm{e}^{-n}$. The hypothesis of decidable membership oracle problem is mild for token-by-token models by Theorem 3.4, so the impossibility applies to next-token models, though it is an existence-and-rates result about a statistical abstraction rather than a measurement of a trained network.

The model abstracts away from the training algorithm and the architecture: there is no finite network, optimization procedure, or empirical language corpus in the theorems. The online positive results can hallucinate before their finite stabilization time and may then suffer mode collapse, generating only from a thin subset of the target language (Sections 1 and 4 of [[kleinberg2024language]]). The statistical impossibility leaves open how much further the class of generators satisfying the impossibility can be extended, and the Pareto frontier between hallucination and what a generator must omit under approximate breadth (Open Questions 1 and 2 of [[kalavasis2024limits]]). The paper's later sections study relaxed notions of breadth and settings with extra information such as negative examples, and the online and statistical results are proved under unrestricted computability rather than polynomial time.

## Relation to other ideas

- **Identification versus generation.** The classical Gold–Angluin theory asks for [[Identification in the limit (definition)|identification in the limit]], and Angluin's characterization makes the property rare among infinite collections. Generation only asks for valid unseen strings, which is why it is possible for every countable collection of infinite languages; [[charikar2024exploring]] shows that exhaustive generation is not equivalent to identification, while [[kalavasis2024limits]] shows that in the statistical setting with breadth, for decidable generators, it is as hard as identification for non-identifiable collections.
- **Formal-language recognition.** A [[Formal-language recognition task]] asks whether a given string belongs to a language or which symbols can follow a prefix. Generation in the limit is a different specification: the algorithm never decides membership of arbitrary strings and never identifies the language; it only emits new strings that must eventually belong to the target language.
- **Language models and hallucination.** [[Hallucination]] names producing strings outside the valid set, and mode collapse names the failure of covering the whole target language. The theorems formalize a trade-off between eventual validity and eventual breadth in an adversarial, assumption-free model, and suggest that feedback with negative examples can change what is possible; they do not claim that trained large language models obey these bounds or that any particular training method achieves them.
- **Open questions.** The validity–breadth trade-off left open by [[kleinberg2024language]] is answered in part by the exhaustive-generation impossibility above. [[kalavasis2024limits]] records the open questions of extending the class of generators for which the impossibility holds, the Pareto frontier between hallucination and mass omitted under approximate breadth, a best-of-both-worlds algorithm that is consistent and achieves breadth whenever identification is possible, a black-box transformation from online generation in the limit to exact exponential rates in the statistical setting, and tight rates for identification and generation with positive examples.
