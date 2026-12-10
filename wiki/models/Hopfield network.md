---
type: model
summary: "An associative memory whose stored patterns are the minima of an energy function, from the binary network of Hopfield to the continuous network whose update is transformer attention."
home: "[[Model systems]]"
prerequisites: ["[[Attention mechanism]]"]
frameworks: []
explains: []
review: draft
---

> [!claim]
> A Hopfield network stores patterns as the low points of an energy function, so that a partial cue settles into one of them; sharpening the interaction raises the number of patterns it holds from a constant per unit to a power of it, and the continuous version's update rule is the attention of a transformer when its inverse temperature is one over the square root of the key dimension.

A **Hopfield network** is an associative memory built by descent on an energy. Its state is a vector, its stored patterns fix a function of that state, and the update moves the state downhill until it reaches a minimum, which is meant to be one of the stored patterns. The classical network, which [[krotov2016dense]] present as the standard model of associative memory, has binary units and a quadratic energy, and holds a number of random patterns proportional to the number of units. Raising the power of the interaction, which gives a dense associative memory, raises the count to a power of the number of units, and making the state continuous with an exponential interaction gives the modern Hopfield network of [[ramsauer2021hopfield|Ramsauer et al.]], which holds exponentially many random patterns on a sphere and whose softmax update is the attention of a transformer. The page covers the classical model, the family between the two, and the continuous model, together with what is proved about each.

## Definition

The classical model is the quadratic case; its state is binary and its memories are the weights.

![[Hopfield network (definition)]]

Replacing the quadratic form by a sum of powers of the overlaps is the dense associative memory. The power is the one parameter of the family, and the quadratic case is its value two.

![[Dense associative memory]]

The modern Hopfield network makes the state continuous and the interaction exponential. The energy gains a quadratic term that keeps the state's norm finite, which a binary state does not need.

![[Modern Hopfield network]]

The three definitions share the stored patterns, the state and the energy; what changes is the interaction between a pattern and the state, and whether the state takes two values or any vector. The [[Storage capacity of an associative memory]] is the number that separates them, and it is read against the number of units, not against the number of patterns.

## Why theory uses it

**The dynamics is a descent, so the result is a guarantee rather than a hope.** Every update lowers the energy, and the energy is bounded below, so the dynamics cannot continue indefinitely; in the continuous model this is proved as convergence of the energy to the energy of a fixed point. The classical network has the property by construction, and the continuous model has it as a theorem: the softmax update is the concave-convex procedure for its energy, and the energy converges to that of a fixed point.

![[The update of a modern Hopfield network converges to a fixed point of its energy]]

The theorem is about convergence and not about what is reached. The fixed point may be a stored pattern, a state that averages a few patterns, or the average of all of them, and which one it is depends on where the state starts and on how the patterns are arranged.

**Sharper interactions buy capacity.** The cost of the quadratic energy is cross-talk: with too many memories, the terms of the other memories overwhelm the term of the one being retrieved, and the network settles on a mixture. A sharper interaction makes the term of the nearest memory dominate sooner. For random binary patterns the count rises from a constant times the number of units to a power of it, and the derivation is a Gaussian estimate of when a single unit becomes unstable.

![[Storage capacity of a dense associative memory grows as a power of the number of neurons]]

The estimate is not a proof: it treats the cross-talk as Gaussian and fixes a tolerated error probability, and the constant depends on that tolerance. What it shows is the mechanism by which a sharper interaction raises the count, and the source gives the classical case at power two as the well-known $0.14\,d$ result.

**A continuous state with an exponential interaction buys exponential capacity.** On a sphere of fixed radius, random patterns are stored with probability at least $1-\delta$ for a tolerated failure probability $\delta$, and their number grows exponentially with the dimension rather than as a power.

![[A modern Hopfield network stores exponentially many patterns]]

The bound is stated with a constant that exceeds one in the settings the source evaluates, and it is about patterns drawn at random and separated enough to have disjoint basins. It is not a count for an arbitrary arrangement of patterns.

## What it reproduces

**Retrieval from a partial cue, in one step.** A pattern that is well separated from the others is reached by a single update to within a distance that falls exponentially with its separation, so a layer that is activated once can act as a memory.

![[One update of a modern Hopfield network retrieves a well-separated pattern with exponentially small error]]

On MNIST, [[krotov2016dense]] embed the image and its label in one vector, clamp the visible units and let the classification units make one update; on XOR, three units store the four rows of the truth table, and for the polynomial energy an odd interaction power $r \ge 3$ solves the parity where $r = 1$ and $r = 2$ cannot, while with rectified polynomials the construction solves it for every $r \ge 2$. They report that the cubic rectified polynomial does slightly better than the ReLU case, that higher powers train faster, and that the learned memories move from feature-like to prototype-like as the interaction power grows. These are observations in the paper's own experiments; the paper argues that the capacity calculation justifies the expected performance in the prototype regime, but the observations are not derived from it.

**Attention as retrieval.** The update of the continuous model is a softmax-weighted average of the stored patterns, with the weights given by the inner products of the state with the patterns. That is the same computation as one attention layer, with the patterns as keys, the states as queries and the patterns mapped by a value matrix as values.

![[The update of a modern Hopfield network is the attention of a transformer]]

The identity is algebraic and holds for one layer. [[ramsauer2021hopfield]] use it to read the heads of a pretrained BERT model as averaging over a very large, a large, a medium or a small number of patterns, and to build Hopfield layers for pooling, memory and prototype learning; those readings are about the model in which they were made, not part of the identity.

## Relation to other ideas

- [[Attention mechanism]] is the computation that the continuous update realizes; the identity above is the precise sense in which attention is retrieval from an associative memory.
- [[Linear attention model]] removes the softmax from the layer, which takes it away from the Hopfield update and towards a linear memory; the two constructions are different models of what a layer computes.
- [[Memorization capacity]] counts the pairs a network can fit exactly, which is a different question from the number of patterns an energy function can hold as separate minima.
- [[Transformers]] are the architecture in which the attention reading is used, and the identity says nothing about how their weights are trained.

## What it leaves out

- **The patterns are given to the theorems, not learned by them.** The capacity and retrieval results are about a fixed set of memories. [[krotov2016dense]] learns the memories by backpropagation in its MNIST experiment, and [[ramsauer2021hopfield]] train Hopfield layers in their experiments, but how a network learns patterns from data is outside the capacity calculation.
- **The guarantees are about the model, not about deep networks.** The convergence theorem holds for the update rule of the continuous network, and the capacity theorems hold for random patterns on a sphere. A deep network with attention is neither, and the paper proves the identity for one layer, not for a stack.
- **Separation is assumed, not arranged.** The retrieval bound is strong only for patterns whose inner products with the others are much smaller than with themselves. The capacity theorem is about random patterns on a sphere, and its proof needs them to be separated; a set of correlated patterns is not covered.
- **The exponentials hide constants.** The capacity bound has a constant that is above one only in particular settings of temperature, radius and dimension, and the retrieval bound has a factor equal to the number of other patterns in front of the exponential. Neither is a statement that a network of a given size holds a given number of arbitrary patterns.
- **No figure of this wiki shows the subject.** No interactive figure plots the energy, the capacity or the retrieval of a Hopfield network, so the page shows none; the claims above are stated in their notes with the passages of the papers they come from.
