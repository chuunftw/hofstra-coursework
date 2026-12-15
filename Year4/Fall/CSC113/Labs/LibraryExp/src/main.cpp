#include <Arduino.h>
#include <mylib.h>

MyLibClass myLibObject;

void setup() {
  // put your setup code here, to run once:
  Serial.begin(9600);
}

void loop() {
  mylib_function();
  myLibObject.mylib_method(); 
  // put your main code here, to run repeatedly:
}

