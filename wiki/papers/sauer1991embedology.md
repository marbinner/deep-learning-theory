---
type: paper
title: "Embedology"
authors: [Tim Sauer, James A. Yorke, Martin Casdagli]
year: 1991
venue: "Journal of Statistical Physics 65(3-4), 579-616"
doi: 10.1007/BF01053745
url: "https://math.gmu.edu/~tsauer/pre/embedology.pdf"
summary: "Proves that almost every smooth measured quantity determines the state of a dynamical system on a compact set, which may be a fractal, from more successive values than twice the dimension of the set."
review: draft
---

## What it shows

The paper gives a meaning to "almost every" for functions, and uses it for the reconstruction of a hidden state from measurements.

- **Prevalence.** A set of functions is *prevalent* if there is a finite-dimensional space of changes such that, from every function, almost every change leads into the set. Almost every is meant in the sense of Lebesgue measure on the space of changes (Definition 2.1, which follows work of two of the authors with B. Hunt). For a space of finite dimension this is the usual meaning of almost every.
- **Several quantities at once.** Let a compact set have the box-counting dimension $D$. Almost every smooth map into a space of more than $2D$ dimensions is one-to-one on this set, and it keeps the smooth structure of the manifolds that the set contains (Theorem 2.3).
- **One quantity at several times.** Let the state move by an invertible smooth map. Then more than $2D$ successive values of almost every smooth quantity determine the state on the set, if there are not too many periodic points of low period and the linearizations at them have distinct eigenvalues (Theorem 2.7). For a differential equation that is measured at a fixed interval of time, there must in particular be no periodic orbit whose period is this interval or twice as long (Theorem 2.5).
- **Which changes suffice.** For one quantity at several times, the changes can be polynomials in the coordinates of the state, of degree up to twice the number of measured values (Remark 2.8).
- **Fewer values.** For almost every map with at most $2D$ components, the points that it confuses with a point at least a given distance away form a set of dimension at most $2D$ less the number of components (Theorem 2.10).
- **Averages.** The result also holds for more than $2D$ independent linear combinations of successive values, such as moving averages, if no point is periodic with a period of at most the number of successive values that are used (Theorem 3.1).

> [!notation]
> - $D$ — the box-counting dimension of the set of states.

## Limits

- The measured quantity varies over all smooth functions while the system stays fixed. The results say nothing about one given quantity, because the exceptional set can contain the one that we have in mind. An example is the loss, measured along its own gradient flow.
- The values are successive values of the quantity. The derivatives of the quantity in time, as in Theorem 3 of [[takens1981detecting]], are not treated.
- The values are exact. The effect of noise is discussed only through examples of averaging filters (Section 3.2).
