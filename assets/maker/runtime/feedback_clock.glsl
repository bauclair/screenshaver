// Screenshaver grants fractional steps to native feedback passes that use
// screenshaverFeedbackStep. Other hosts use one full step per frame.
#ifdef SCREENSHAVER_NATIVE_FEEDBACK
uniform float screenshaverFeedbackStep;
uniform int screenshaverFeedbackTick, screenshaverFeedbackTickAdvanced;

float makerFeedbackStep() {
    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackStep : 1.0;
}

int makerFeedbackTick() {
    return screenshaverFeedbackStep > 0.0 ? screenshaverFeedbackTick : iFrame;
}

bool makerFeedbackTickAdvanced() {
    return screenshaverFeedbackStep <= 0.0 || screenshaverFeedbackTickAdvanced != 0;
}

float makerFeedbackTime(float fps, float period) {
    return screenshaverFeedbackStep > 0.0 ? mod(iTime, period) : mod(float(iFrame) / fps, period);
}
#else
float makerFeedbackStep() { return 1.0; }
int makerFeedbackTick() { return iFrame; }
bool makerFeedbackTickAdvanced() { return true; }
float makerFeedbackTime(float fps, float period) { return mod(float(iFrame) / fps, period); }
#endif
