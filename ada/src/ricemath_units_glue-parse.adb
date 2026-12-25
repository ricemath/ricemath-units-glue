with Ada.Strings.Fixed;
with Ricemath_Units_Glue.Lookup, Ricemath_Units_Glue.Convert;
with Ricemath_Units_Glue.Float_Ops;

package body Ricemath_Units_Glue.Parse is
   package L is new Ricemath_Units_Glue.Lookup (A);
   package C is new Ricemath_Units_Glue.Convert (A);
   package F is new Ricemath_Units_Glue.Float_Ops (A.Real);
   use A;
   generic
      Text : String;
      Status : in out Error;
   package Engine is
      procedure Run (Value : out Unit);
   end Engine;
   package body Engine is
      S         : constant String (1 .. Text'Length) := Text;
      Pos       : Positive := 1;
      Depth     : Positive := 1;
      type Frame is record
         Acc : Unit := One;
         Op  : Character := '*';
      end record;
      Stack     : array (1 .. 9) of Frame;  --  Bounded grammar stack.
      U, V, W   : Unit := One;
      Need_Atom : Boolean := True;
      procedure Fail (Reason : String) is
      begin
         Status := (Syntax, Pos - 1, To_Text (Reason));
      end Fail;
      function Peek return Character
      is (if Pos <= S'Last then S (Pos) else Character'Val (0));
      procedure Spaces is
      begin
         while Peek = ' ' loop
            Pos := Pos + 1;
         end loop;
      end Spaces;
      procedure Symbol is
         Start : constant Positive := Pos;
      begin
         while Pos <= S'Last loop
            if Peek in 'A' .. 'Z' | 'a' .. 'z' | '_' then
               Pos := Pos + 1;
            elsif Peek = Character'Val (16#C2#)
              and then Pos < S'Last
              and then S (Pos + 1) = Character'Val (16#B5#)
            then
               Pos := Pos + 2;
            else
               exit;
            end if;
         end loop;
         if Pos = Start then
            Fail ("a unit, '1' or '(' is expected");
            return;
         end if;
         L.Find_Unit (S (Start .. Pos - 1), U, Status);
         if Status.Kind in Unknown_Unit | Prefix_Not_Allowed then
            Status.Position := Status.Position + Start - 1;
         elsif Status.Kind = Ok and then U.Offset.Num /= 0 then
            Status := (Affine_In_Compound, Start - 1);
         end if;
      end Symbol;
      procedure Exponent is
         First          : constant Positive := Pos;
         Negative       : constant Boolean := Peek = '-';
         K, Digits_Read : Natural := 0;
      begin
         if Peek in '+' | '-' then
            Pos := Pos + 1;
         end if;
         while Peek in '0' .. '9' loop
            K :=
              Natural'Min
                (100, K * 10 + Character'Pos (Peek) - Character'Pos ('0'));
            Digits_Read := Digits_Read + 1;
            Pos := Pos + 1;
         end loop;
         if Digits_Read = 0 then
            Fail ("an integer exponent is expected");
         elsif K > 99 then
            Pos := First;
            Fail ("the exponent is larger than 99");
         else
            Power_Unit (U, (if Negative then -K else K), V, Status);
            U := V;
         end if;
      end Exponent;
      procedure Atom is
      begin
         if Peek = '(' then
            if Depth = 9 then
               Fail ("more than 8 open parentheses");
               return;
            end if;
            Pos := Pos + 1;
            Depth := Depth + 1;
            Stack (Depth) := (others => <>);
         else
            if Peek = '1' then
               Pos := Pos + 1;
               U := One;
            else
               Symbol;
            end if;
            Need_Atom := False;
         end if;
      end Atom;
      procedure Run (Value : out Unit) is
      begin
         Value := One;
         Status := (Kind => Ok);
         for Row of
           L.Units
           when Row.Value.Offset.Num /= 0
           and then Image (Row.Symbol)
                    = Ada.Strings.Fixed.Trim (S, Ada.Strings.Both)
         loop
            Value := Row.Value;
            return;
         end loop;
         loop
            Spaces;
            if Need_Atom then
               Atom;
            else
               if Peek = '^' then
                  Pos := Pos + 1;
                  Spaces;
                  Exponent;
               end if;
               if Status.Kind /= Ok then
                  return;
               end if;
               V := Stack (Depth).Acc;
               if Stack (Depth).Op = '*' then
                  Product (V, U, W, Status);
               else
                  Quotient (V, U, W, Status);
               end if;
               if Status.Kind /= Ok then
                  return;
               end if;
               Stack (Depth).Acc := W;
               Spaces;
               if Peek in '*' | '/' then
                  Stack (Depth).Op := Peek;
                  Pos := Pos + 1;
                  Need_Atom := True;
               elsif Depth > 1 then
                  if Peek /= ')' then
                     Fail ("missing ')'");
                     return;
                  end if;
                  U := W;
                  Depth := Depth - 1;
                  Pos := Pos + 1;
               else
                  if Pos <= S'Last then
                     Fail ("unexpected byte after the expression");
                  else
                     Value := W;
                  end if;
                  return;
               end if;
            end if;
            if Status.Kind /= Ok then
               return;
            end if;
         end loop;
      end Run;
   end Engine;
   procedure Parse_Unit (Text : String; Value : out Unit; Status : out Error)
   is
      package P is new Engine (Text, Status);
   begin
      P.Run (Value);
   end Parse_Unit;
   procedure Convert_Text
     (Value : Real; From, To : String; Result : out Real; Status : out Error)
   is
      U, V : Unit;
   begin
      Result := 0.0;
      if not F.Is_Finite (Value) then
         Status := Invalid ("value", "must be finite");
         return;
      end if;
      Parse_Unit (From, U, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Parse_Unit (To, V, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      C.Convert (Value, U, V, Result, Status);
   end Convert_Text;
   procedure Convert_Text
     (Value    : Measured;
      From, To : String;
      Result   : out Measured;
      Status   : out Error)
   is
      U, V : Unit;
   begin
      Result := (Value => 0.0, Std_Dev => 0.0);
      if not F.Is_Finite (Value.Std_Dev) then
         Status := Invalid ("std_dev", "must be finite");
         return;
      elsif Value.Std_Dev < 0.0 then
         Status := Invalid ("std_dev", "must not be negative");
         return;
      elsif not F.Is_Finite (Value.Value) then
         Status := Invalid ("value", "must be finite");
         return;
      end if;
      Parse_Unit (From, U, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      Parse_Unit (To, V, Status);
      if Status.Kind /= Ok then
         return;
      end if;
      C.Convert (Value, U, V, Result, Status);
   end Convert_Text;
end Ricemath_Units_Glue.Parse;
