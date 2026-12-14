#include <Arduino.h>
#include <mylib.h>

MyLibClass myLibObject;

void setup() {
  // put your setup code here, to run once:
  Serial.begin(9600);
}

void loop() {
  Serial.println("lib usage example");
  mylib_function();
  myLibObject.mylib_method();
  delay(1000);
}

