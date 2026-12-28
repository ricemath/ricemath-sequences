import CRiceMathSequences
func probe() { var o: UInt64 = 0; var d = RmSequencesErrorDetail(); _ = rm_sequences_totient(1, &o, &d)
 var x: UInt64 = 0; _ = rm_sequences_prime_count_work_len(5, &x, &d) }
