---
type: foundation
summary: Expanding a real-valued function on the Boolean cube in the parity functions, the orthonormal basis in which parity-like targets are described.
home: "[[Foundations]]"
prerequisites: []
review: draft
---

> [!claim]
> Every real-valued function on the Boolean cube has a unique expansion in the parity functions, which form an orthonormal basis: the coefficients are the inner products of the function with the parities, their squares sum to the mean square of the function, and the influence of a coordinate is the Fourier weight on the sets that contain it.

**Fourier analysis of Boolean functions** is the study of a function on the Boolean cube through its expansion in the parity functions. The cube is $\{-1,1\}^{d}$, and the parity function on a set $A$ of coordinates is the product $\chi_{A}(x)=\prod_{i\in A}x_{i}$. The expansion writes a function as a real linear combination of the $2^{d}$ parity functions, one for each subset of the coordinates, and the coefficients of that combination are the Fourier coefficients. Two facts make the expansion useful: the parity functions are orthonormal under the uniform measure on the cube, and a coefficient is the inner product of the function with the corresponding parity. From them follow the identity that reads the squared norm of a function off its coefficients, and the formula that reads the influence of a coordinate off the coefficients of the sets that contain it.

The subject is the Boolean counterpart of the expansion of a function of Gaussian inputs in Hermite polynomials, which this wiki keeps on [[Hermite polynomials]]. It matters for deep learning theory because a parity is easy to describe and, as the pages on hardness and sparse parity show, hard for correlation-based methods to learn, and the Fourier expansion is the language in which that description is made: a parity is a single Fourier component, and it is orthogonal to every function that uses only other coordinates. The page states the definitions and the four facts that the rest of the wiki uses. It is a foundation, not a result about networks: it describes functions on the cube, and it says nothing by itself about how a network is trained.

## Definition

The Fourier expansion is the representation of a function as a multilinear polynomial in the coordinates.

![[Fourier expansion on the Boolean cube]]

The expansion is unique because the parity functions are a basis: a function on the $2^{d}$ points of the cube is determined by its $2^{d}$ values, and the parity functions are $2^{d}$ independent functions. The coefficient $\widehat{f}(A)$ is the coordinate of $f$ along $\chi_{A}$, so the whole function is recovered from the list of its $2^{d}$ coefficients. The source's running example is the maximum of two bits, whose expansion is

$$\max_{2}(x_{1},x_{2})=\tfrac{1}{2}+\tfrac{1}{2}x_{1}+\tfrac{1}{2}x_{2}-\tfrac{1}{2}x_{1}x_{2},$$

so its coefficients are one half on the empty set, on each single coordinate and on the pair, with the sign of the pair negative ([[odonnell2014analysis]], Eq. (1.1)).

## The parity functions are an orthonormal basis

The linear algebra that makes the expansion work is the orthonormality of the parity functions.

![[The parity functions form an orthonormal basis of the Boolean cube]]

The inner product is the average of the product over the uniform cube, so the statement is that the average of $\chi_{A}(x)\chi_{A'}(x)$ is one when the two sets are equal and zero otherwise. Since the product of two parities is the parity on the symmetric difference of their sets, this is the statement that a nonempty parity has mean zero and the empty parity has mean one.

Orthonormality turns the coefficient into a projection, and that is the form in which the expansion is used.

![[A Fourier coefficient is the inner product with a parity]]

The coefficient formula is the reason the expansion is a tool for learning as well as for algebra: it says that a coefficient can be estimated from samples by averaging the product of the function with the parity, which is a bounded random variable when the function is Boolean-valued. The source uses this to estimate any fixed coefficient from random examples ([[odonnell2014analysis]], Proposition 3.30), and the whole low-degree algorithm of its Section 3.4 rests on it.

A parity is the simplest case. If $f=\chi_{A}$, then its coefficient on $A$ is one and every other coefficient is zero, because $\chi_{A}$ is already one of the basis functions. A parity on $k$ coordinates therefore has exactly one nonzero Fourier coefficient, on a set of size $k$. Under the uniform cube it is orthogonal to every function whose expansion uses only sets different from $A$. The statement in [[Hardness of learning neural networks]] that two distinct parities agree on exactly half of the inputs is this orthogonality written as a count: their inner product is zero, so neither carries any correlation with the other.

## Facts used in this wiki

The first fact is that the squared norm of a function is the sum of the squares of its coefficients.

![[Parseval's identity on the Boolean cube]]

For a Boolean-valued function the mean square is one, so the squared coefficients are nonnegative and sum to one: they form a probability distribution on the subsets of coordinates. The source calls this distribution the spectral sample of the function ([[odonnell2014analysis]], Definition 1.18); a draw from it is a random subset of the coordinates. The distribution is the precise sense in which a function's Fourier weight is concentrated on some sets and absent from others, and a function whose weight is concentrated on sets of small size is the one that the source's low-degree learning results apply to.

The second fact is the formula for the influence of a coordinate.

![[The influence of a coordinate is its Fourier weight]]

The formula makes the parity case explicit. The parity on a set $A$ of $k$ coordinates has Fourier weight one on $A$ and zero elsewhere, and $A$ contains each of its $k$ coordinates, so each of those coordinates has influence one and every other coordinate has influence zero. Every coordinate in the support matters on every input, and the total influence is $k$. This is the opposite of a function that depends on many coordinates weakly: a parity has no coordinate that can be ignored, which is why [[Hardness of learning neural networks]] uses a parity as the simplest target that shows the algorithmic failure.

## Evidence and limits

The four statements are exact identities about functions on the cube. They are not asymptotic, they are not empirical, and they do not depend on a model, an architecture or an algorithm: the only structure they use is the uniform measure on $\{-1,1\}^{d}$ and the real field. The source proves them in its first two chapters ([[odonnell2014analysis]], Chapters 1 and 2), and the proofs are the short linear-algebra arguments reproduced in the notes.

What the page does not do is equally important. It describes a function, not a training procedure. The coefficient formula says that a coefficient can be estimated from random examples, but it does not say that a network trained by gradient descent finds the parity, and the source's learning results ([[odonnell2014analysis]], Sections 3.4 and 3.5) are about algorithms with access to examples or queries, not about gradient descent. The hardness results that this wiki states for parities are about the target and about specific algorithms, and they stand on their own pages.

A small Fourier coefficient is also not the same as a small influence, and the page keeps the two apart. A coefficient is the inner product of the function with one parity (for a Boolean-valued function, the correlation in the source's sense); an influence measures how often one coordinate changes the value. The parity has a coefficient of one on its own set and influence one on every coordinate in that set. The two quantities answer different questions, and the formula of the second fact is the one to use when the question is whether a coordinate matters.

The source's Chapter 11 ([[odonnell2014analysis]], Chapter 11) develops the analogous expansion for functions of Gaussian inputs, in Hermite polynomials. That is a different basis for a different input distribution, and this wiki keeps it on [[Hermite polynomials]] rather than mixing the two.

## Where it is used

- [[Hardness of learning neural networks]] uses the orthogonality of distinct parities when it says that a parity is far from every function that depends on a few coordinates and that two distinct parities have zero correlation, which is the starting point of its argument that a gradient method sees almost no signal about the relevant coordinates.
- [[Sparse parity]] is the model system of a target that is a parity on a small hidden set. Its Fourier expansion has one nonzero coefficient, and the uniform cube makes distinct parities orthogonal, which is why a learner that guesses the wrong set gets no correlation.
- [[Sparse parity needs exponentially many statistical queries]] is stated for the same target. Its lower bound rests on the fact that a query has a non-trivial correlation with only a small fraction of the possible parities, which is the orthogonality of the parity functions read as a statement about correlations.
- [[Staircase property]] reads a Boolean target off its Fourier--Walsh coefficients: the merged-staircase condition is a condition on the sets on which those coefficients are nonzero, and a parity is the extreme case in which the one set adds all of its coordinates at once.
- [[A hard-attention transformer cannot model Parity or 2Dyck]] is a limitation on what a transformer can compute, stated for the parity function as a Boolean function; the Fourier expansion is the description of that function, not the proof of the limitation.
- [[Hermite polynomials]] is the planned foundation for the Gaussian analogue, the expansion that plays the same role for functions of Gaussian inputs.
