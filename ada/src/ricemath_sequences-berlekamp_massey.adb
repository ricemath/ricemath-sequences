package body Ricemath_Sequences.Berlekamp_Massey
  with SPARK_Mode => Off  --  Same reason as the spec.
is

   function Sub_Mod (A, B, P : U64) return U64
   is (if A >= B then A - B else P - (B - A));

   function Berlekamp_Massey
     (Seq   : U64_Array;
      P     : U64;
      Out_C : in out U64_Array;
      Work  : in out U64_Array) return Length_Result
   is
      Size : constant Natural := Seq'Length;
      --  Index 0 of the Rust slices is the first index here.
      O    : constant Integer := Out_C'First;
      W    : constant Integer := Work'First;
      C    : constant Integer :=
        Work'First + Size + 1;  --  start of the copy half

      function Term (N : Natural) return U64
      is (Seq (Seq'First + N));
      function Prev (I : Natural) return U64
      is (Work (W + I));

      Length : Natural := 0;
      Shift  : Natural := 1;
      Last   : U64 := 1;
      Disc   : U64;
      Factor : U64;
   begin
      if not Is_Prime (P) then
         return (Ok => False, Failure => Invalid ("p", "must be prime"));
      end if;
      if (for some V of Seq => V >= P) then
         return
           (Ok      => False,
            Failure => Invalid ("seq", "elements must be below p"));
      end if;
      if Out_C'Length < Size then
         return (Ok => False, Failure => Invalid ("out", "buffer too short"));
      end if;
      if Long_Long_Integer (Work'Length) < 2 * (Long_Long_Integer (Size) + 1)
      then
         return (Ok => False, Failure => Invalid ("work", "buffer too short"));
      end if;
      for I in 0 .. Size loop
         Work (W + I) := (if I = 0 then 1 else 0);
      end loop;
      Out_C := [others => 0];
      for N in 0 .. Size - 1 loop
         Disc := Term (N);
         for J in 0 .. Length - 1 loop
            if J < N then
               Disc :=
                 Sub_Mod
                   (Disc,
                    Sub_Mod
                      (0, Mul_Mod (Out_C (O + J), Term (N - J - 1), P), P),
                    P);
            end if;
         end loop;
         if Disc = 0 then
            Shift := Shift + 1;
         else
            Factor := Mul_Mod (Disc, Pow_Mod (Last, P - 2, P), P);
            Work (C) := 1;
            for I in 1 .. Size loop
               Work (C + I) := Out_C (O + I - 1);
            end loop;
            for J in 0 .. Size - 1 loop
               if J + 1 >= Shift and then J + 1 - Shift <= Size then
                  Out_C (O + J) :=
                    Sub_Mod
                      (Out_C (O + J),
                       Mul_Mod (Factor, Prev (J + 1 - Shift), P),
                       P);
               end if;
            end loop;
            if Length <= N / 2 then
               Length := N + 1 - Length;
               for I in 0 .. Size loop
                  Work (W + I) := Work (C + I);
               end loop;
               Last := Disc;
               Shift := 1;
            else
               Shift := Shift + 1;
            end if;
         end if;
      end loop;
      for J in 0 .. Length - 1 loop
         Out_C (O + J) := Sub_Mod (0, Out_C (O + J), P);
      end loop;
      return (Ok => True, Length => Length);
   end Berlekamp_Massey;

end Ricemath_Sequences.Berlekamp_Massey;
