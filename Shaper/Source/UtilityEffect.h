// SPDX-License-Identifier: GPL-3.0-only
// Fazıl Irak · 03.11.2026
// Width ve tek VST3 barındıran FX: aynı Gate eğrisi, ayrı ses motoru.
#pragma once
#include <JuceHeader.h>
#include "ForwardParameter.h"

class UtilityEffect final : public juce::AudioProcessor {
public:
    explicit UtilityEffect(bool external);
    ~UtilityEffect() override;
    const bool external;
    std::unique_ptr<juce::AudioProcessor> curve;
    juce::AudioProcessorValueTreeState state;
    juce::String loadPlugin(const juce::File&);
    juce::String pluginName();
    bool setHostedParameter(const juce::String&,float);
    // The FX curve can drive one automatable parameter of the hosted plugin between "modMin" and "modMax".
    struct HostedParameterInfo{juce::String id,name;};
    std::vector<HostedParameterInfo> hostedParameters();
    bool setModulationTarget(const juce::String&); // empty id = off; the id is kept even if the plugin lacks it
    juce::String modulationTarget();
    bool modulationActive(); // a target is chosen and found in the loaded plugin
    float hostedParameterValue(const juce::String&);
    void showPluginEditor();
    void closePluginEditor();
    void editorClosed(); // closes the plugin window with the Jellybone editor; a pinned one is remembered and reopens with it
    void setPluginWindowPinned(bool);
    std::function<void()> onStateChanged; // set by the rack: marks the host project as changed (state that is not a parameter)
    void stateChanged(){if(onStateChanged)onStateChanged();}
    bool pluginWindowPinned() const{return pinned;}
    void syncWindowOpen();   // called by the editor timer: remembers whether the plugin window is showing
    bool consumeReopen();    // true when a pinned plugin window was open at save time and should come back
    void prepareToPlay(double,int) override;
    void releaseResources() override;
    void processBlock(juce::AudioBuffer<float>&,juce::MidiBuffer&) override;
    bool isBusesLayoutSupported(const BusesLayout& l) const override {return l.getMainInputChannelSet()==juce::AudioChannelSet::stereo()&&l.getMainOutputChannelSet()==juce::AudioChannelSet::stereo();}
    const juce::String getName() const override {return external?"FX":"Width";}
    bool acceptsMidi() const override{return true;}
    bool producesMidi() const override{return false;}
    bool isMidiEffect() const override{return false;}
    double getTailLengthSeconds() const override{return external?30.:0.;}
    bool hasEditor() const override{return true;}
    juce::AudioProcessorEditor* createEditor() override;
    int getNumPrograms() override{return 8;}
    int getCurrentProgram() override{return program;}
    const juce::String getProgramName(int) override;
    void setCurrentProgram(int) override;
    void changeProgramName(int,const juce::String&) override{}
    void getStateInformation(juce::MemoryBlock&) override;
    void setStateInformation(const void*,int) override;
    // Sentetik testlerde de aynı Mid/Side dönüşümü kullanılır. Mono toplamı korunur.
    static std::pair<float,float> widthSample(float l,float r,float width) {
        const float mid=.5f*(l+r),side=.5f*(l-r)*width;return {mid+side,mid-side};
    }
private:
    juce::AudioPluginFormatManager formats;
    juce::CriticalSection pluginLock;
    std::unique_ptr<juce::AudioPluginInstance> plugin;
    std::unique_ptr<juce::DocumentWindow> pluginWindow;
    juce::PluginDescription description;
    juce::String status{"No VST3 loaded"};
    juce::String modId;                          // saved with the session; guarded by pluginLock
    juce::AudioProcessorParameter* modParam=nullptr; // owned by plugin; guarded by pluginLock
    std::atomic<bool> hasWinPos{false};          // the plugin window was moved or restored: reopen it at winX/winY
    std::atomic<int> winX{0},winY{0};
    std::atomic<bool> windowOpen{false};         // plugin window was showing; saved only while pinned
    std::atomic<bool> pinned{false};             // hosted plugin window stays on top and open; saved with the session
    float modSent=-1.f;                          // last value sent from the audio thread
    juce::AudioBuffer<float> cv,wet,delay,curveDelay;
    juce::MidiBuffer events;
    juce::SmoothedValue<float> motion,outputMix,outputGain,outputWidth;
    double sampleRate=48000.;
    int capacity=0,write=0,curveWrite=0,lookahead=0,program=0;
    static juce::AudioProcessorValueTreeState::ParameterLayout layout(bool);
};
