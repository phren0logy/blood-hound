# Working on tags

Use the [Hound workspace](../README.md#verify-one-component) for setup and checks.
The [component guide](README.md) describes the interface. The [earlier results](CLAIMS.md)
apply to the revisions and compiler versions named there.

The [answer callback](tags/answers.blood) now returns a second slice of
cited omissions in place of the budget flag. Both slices use one source
lookup and the same final access check. The [local search command](lab/worker/answers.blood)
prints those citations without the skipped text. The picker score protocol
is unchanged. Ranking still has no way to identify a contradiction on its own.
